use crate::model::GoverningDocument;

pub(crate) trait GoverningDocumentRepository: Send + Sync {
    fn load_documents(&self) -> Vec<GoverningDocument>;
}
