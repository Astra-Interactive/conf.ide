#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GitEnvironment {
    Inherited,
    WithoutRepository,
}
