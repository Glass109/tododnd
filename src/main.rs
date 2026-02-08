mod menu_entry;
mod note;
mod note_manager;

use crate::note_manager::NoteManager;

fn main() {
    let mut note_manager = NoteManager::new();
    if let Err(e) = note_manager.initialize() {
        eprintln!("Error al inicializar: {}", e);
        std::process::exit(1);
    }
    note_manager.run();
}
