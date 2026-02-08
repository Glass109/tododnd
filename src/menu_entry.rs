use std::fmt;

#[derive(Debug, Clone)]
pub enum MenuEntryKind {
    NewNote,
    NoteItem(usize),
    Exit,
}

#[derive(Debug, Clone)]
pub struct MenuEntry {
    pub display_name: String,
    pub kind: MenuEntryKind,
}

impl MenuEntry {
    pub fn defaults() -> Vec<MenuEntry> {
        vec![
            MenuEntry {
                display_name: "Nueva nota".to_string(),
                kind: MenuEntryKind::NewNote,
            },
            MenuEntry {
                display_name: "Salir".to_string(),
                kind: MenuEntryKind::Exit,
            },
        ]
    }
}

impl fmt::Display for MenuEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.display_name)
    }
}
