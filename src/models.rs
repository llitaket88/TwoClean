// Модели данных
use gpui_kit::assets::IconName;
use uuid::Uuid;

#[derive(Debug, Copy, Clone)]
pub enum InfoBaseKind {
    File,
    Srvr,
    Ws,
}

impl InfoBaseKind {
    pub fn label(&self) -> &'static str {
        match self {
            Self::File => "Файловая",
            Self::Srvr => "Клиент-серверная",
            Self::Ws => "Веб-сервер",
        }
    }
    pub fn icon(&self) -> IconName {
        match self {
            Self::File => IconName::HardDrive,
            Self::Srvr => IconName::Server,
            Self::Ws => IconName::Globe,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CacheEntry {
    pub path: String,
    pub uuid: Uuid,
    pub connection: String,
    pub kind: Option<InfoBaseKind>,
    pub display_name: String,
    pub size: u64,
    pub selected: bool,
}

#[derive(Debug, Clone)]
pub struct InfoBase {
    pub name: String,
    pub uuid: Uuid,
    pub connection: String,
    pub kind: InfoBaseKind,
}
