#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GitOutput {
    pub exit_code: Option<i32>,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}
