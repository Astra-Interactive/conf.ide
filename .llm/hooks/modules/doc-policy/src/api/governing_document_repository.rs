use crate::model::GoverningDocument;

pub(crate) trait GoverningDocumentRepository: Send + Sync {
    fn find_documents(&self) -> Vec<GoverningDocument>;
}
