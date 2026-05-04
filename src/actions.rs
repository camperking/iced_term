#[derive(Debug, Clone, PartialEq, Default)]
pub enum Action {
    Shutdown,
    ChangeTitle(String),
    Write(Vec<u8>),
    Resize {
        rows: u16,
        cols: u16,
    },
    #[default]
    Ignore,
}
