use crate::model::HeredocOpening;

impl HeredocOpening {
    pub(crate) fn is_closed_by(&self, line: &str) -> bool {
        let candidate = if self.strips_tabs {
            line.trim_start_matches('\t')
        } else {
            line
        };
        candidate == self.word
    }
}
