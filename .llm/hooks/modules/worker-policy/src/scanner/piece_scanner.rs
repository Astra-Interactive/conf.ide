use crate::model::{HeredocOpening, PendingBody, Piece, ScannedPiece};
use crate::scanner::LevelScanner;
use crate::util::{find_heredoc_opening, is_comment_start, is_python_space, is_separator};

pub(crate) struct PieceScanner {
    pieces: Vec<ScannedPiece>,
    bodies: Vec<String>,
}

impl PieceScanner {
    pub(crate) fn new() -> Self {
        Self {
            pieces: Vec::new(),
            bodies: Vec::new(),
        }
    }

    fn flush(&mut self, frame: &mut LevelScanner) {
        let text = frame.current.trim_matches(is_python_space).to_owned();
        let body_indices = std::mem::take(&mut frame.body_indices);
        frame.current.clear();
        if !text.is_empty() {
            self.pieces.push(ScannedPiece { text, body_indices });
        }
    }

    fn read_bodies(&mut self, text: &[char], start: usize, frame: &mut LevelScanner) -> usize {
        let mut index = start;
        for pending in std::mem::take(&mut frame.pending_bodies) {
            let mut lines: Vec<String> = Vec::new();
            while let Some(rest) = text.get(index..).filter(|rest| !rest.is_empty()) {
                let length = rest.iter().position(|symbol| *symbol == '\n');
                let line: String = rest.iter().take(length.unwrap_or(rest.len())).collect();
                index = length.map_or(text.len(), |length| index + length + 1);
                if pending.opening.is_closed_by(&line) {
                    break;
                }
                lines.push(line);
            }
            if let Some(body) = self.bodies.get_mut(pending.body_index) {
                *body = lines.join("\n");
            }
        }
        index
    }

    fn open_heredoc(
        &mut self,
        frame: &mut LevelScanner,
        rest: &[char],
        opening: HeredocOpening,
    ) -> usize {
        let length = opening.length;
        let body_index = self.bodies.len();
        self.bodies.push(String::new());
        frame.body_indices.push(body_index);
        frame.pending_bodies.push(PendingBody {
            opening,
            body_index,
        });
        frame.current.extend(rest.iter().take(length));
        length
    }

    fn read_symbol(&mut self, frame: &mut LevelScanner, text: &[char], index: usize) -> usize {
        let rest = text.get(index..).unwrap_or_default();
        if let Some(opening) = find_heredoc_opening(rest) {
            return self.open_heredoc(frame, rest, opening);
        }
        match rest {
            ['\\', escaped, ..] => {
                frame.current.push('\\');
                frame.current.push(*escaped);
                2
            }
            ['#', ..] if is_comment_start(text, index) => {
                let newline = rest.iter().position(|symbol| *symbol == '\n');
                newline.unwrap_or(rest.len())
            }
            [quote @ ('\'' | '"'), ..] => {
                frame.quote = Some(*quote);
                frame.current.push(*quote);
                1
            }
            [symbol, ..] => {
                frame.current.push(*symbol);
                1
            }
            [] => 1,
        }
    }

    fn scan_level(
        &mut self,
        text: &[char],
        start: usize,
        is_nested: bool,
        level: usize,
    ) -> Option<usize> {
        if level > Self::MAX_LEVELS {
            return None;
        }
        let mut frame = LevelScanner::new();
        let mut index = start;
        while let Some(rest) = text.get(index..).filter(|rest| !rest.is_empty()) {
            let expands = frame.quote != Some('\'');
            match rest {
                ['$', '(', next @ ..] if expands && next.first() != Some(&'(') => {
                    index = self.scan_level(text, index + 2, true, level + 1)?;
                    frame.current.push_str("$(...)");
                }
                ['`', inner @ ..] if expands => {
                    let closing = inner.iter().position(|symbol| *symbol == '`');
                    let length = closing.unwrap_or(inner.len());
                    let substitution = inner.get(..length).unwrap_or_default();
                    self.scan_level(substitution, 0, false, level + 1)?;
                    frame.current.push_str("`...`");
                    index += length + 2;
                }
                [symbol, next @ ..] if frame.quote.is_some() => {
                    index += frame.read_quoted(*symbol, next.first().copied());
                }
                ['\n', ..] => {
                    self.flush(&mut frame);
                    index = self.read_bodies(text, index + 1, &mut frame);
                }
                [')', ..] => {
                    self.flush(&mut frame);
                    if frame.paren_depth == 0 && is_nested {
                        return Some(index + 1);
                    }
                    frame.paren_depth = frame.paren_depth.saturating_sub(1);
                    index += 1;
                }
                ['(', ..] => {
                    self.flush(&mut frame);
                    frame.paren_depth += 1;
                    index += 1;
                }
                _ if is_separator(text, index) => {
                    self.flush(&mut frame);
                    index += 1;
                }
                _ => index += self.read_symbol(&mut frame, text, index),
            }
        }
        self.flush(&mut frame);
        Some(text.len())
    }

    pub(crate) fn scan(mut self, text: &[char]) -> Option<Vec<Piece>> {
        self.scan_level(text, 0, false, 1)?;
        let bodies = self.bodies;
        let pieces = self.pieces.into_iter().map(|piece| Piece {
            bodies: piece
                .body_indices
                .iter()
                .filter_map(|index| bodies.get(*index).cloned())
                .collect(),
            text: piece.text,
        });
        Some(pieces.collect())
    }

    const MAX_LEVELS: usize = 996;
}
