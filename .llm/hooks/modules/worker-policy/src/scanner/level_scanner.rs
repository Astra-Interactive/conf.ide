use crate::model::PendingBody;

pub(crate) struct LevelScanner {
    pub(crate) current: String,
    pub(crate) body_indices: Vec<usize>,
    pub(crate) pending_bodies: Vec<PendingBody>,
    pub(crate) quote: Option<char>,
    pub(crate) paren_depth: usize,
}

impl LevelScanner {
    pub(crate) fn new() -> Self {
        Self {
            current: String::new(),
            body_indices: Vec::new(),
            pending_bodies: Vec::new(),
            quote: None,
            paren_depth: 0,
        }
    }

    pub(crate) fn read_quoted(&mut self, symbol: char, next: Option<char>) -> usize {
        self.current.push(symbol);
        if let Some(escaped) = next.filter(|_| symbol == '\\' && self.quote == Some('"')) {
            self.current.push(escaped);
            return 2;
        }
        if self.quote == Some(symbol) {
            self.quote = None;
        }
        1
    }
}
