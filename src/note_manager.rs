use crate::menu_entry::{MenuEntry, MenuEntryKind};
use crate::note::{Note, Priority};
use home::home_dir;
use inquire::{Confirm, Select, Text};
use std::error::Error;
use std::fs;

pub struct NoteManager {
    pub notes: Vec<Note>,
}

impl NoteManager {
    pub fn new() -> Self {
        NoteManager { notes: vec![] }
    }

    pub fn initialize(&mut self) -> Result<(), Box<dyn Error>> {
        self.notes = self.read_notes_savedata().unwrap_or_else(|_| {
            println!("No se encontro archivo, primer inicio?");
            self.write_notes_savedata(Some(vec![]))
                .expect("No se pudo crear el savedata inicial");
            vec![]
        });

        Ok(())
    }

    pub fn run(&mut self) {
        loop {
            let mut options = MenuEntry::defaults();
            let notes_menu_entries: Vec<MenuEntry> = self
                .notes
                .iter()
                .enumerate()
                .map(|(index, note)| MenuEntry {
                    display_name: format!("{}", note),
                    kind: MenuEntryKind::NoteItem(index),
                })
                .collect();

            // Insertar notas antes de "Salir" (que es el ultimo de defaults)
            let exit_entry = options.pop().unwrap();
            options.extend(notes_menu_entries);
            options.push(exit_entry);

            self.print_current_notes();

            let answer = Select::new("Menu", options).prompt();

            match answer {
                Ok(selected) => match selected.kind {
                    MenuEntryKind::NewNote => self.create_note(),
                    MenuEntryKind::NoteItem(index) => self.edit_note(index),
                    MenuEntryKind::Exit => {
                        println!("Hasta luego!");
                        break;
                    }
                },
                Err(_) => {
                    println!("Hasta luego!");
                    break;
                }
            }
        }
    }

    fn create_note(&mut self) {
        let title = Text::new("Titulo de la nota:").prompt();

        match title {
            Ok(title) => {
                if title.trim().is_empty() {
                    println!("El titulo no puede estar vacio.");
                    return;
                }
                let note = Note::new(title.trim());
                self.notes.push(note);
                if let Err(e) = self.write_notes_savedata(None) {
                    println!("Error al guardar: {}", e);
                } else {
                    println!("Nota creada exitosamente!");
                }
            }
            Err(_) => {
                println!("Creacion cancelada.");
            }
        }
    }

    fn edit_note(&mut self, index: usize) {
        loop {
            // Verificar que el indice sigue siendo valido (pudo haberse eliminado)
            if index >= self.notes.len() {
                println!("La nota ya no existe.");
                break;
            }

            let note = &self.notes[index];
            let toggle_label = if note.completed {
                "Marcar como pendiente"
            } else {
                "Marcar como completada"
            };

            let edit_options = vec![
                format!("Modificar titulo (actual: {})", note.title),
                format!(
                    "Modificar descripcion (actual: {})",
                    note.description.as_deref().unwrap_or("sin descripcion")
                ),
                format!("Modificar prioridad (actual: {})", note.priority),
                toggle_label.to_string(),
                "Eliminar nota".to_string(),
                "Volver".to_string(),
            ];

            println!("\n--- {} ---", self.notes[index]);

            let answer = Select::new("Editar nota", edit_options).prompt();

            match answer {
                Ok(selected) => {
                    if selected.starts_with("Modificar titulo") {
                        self.edit_title(index);
                    } else if selected.starts_with("Modificar descripcion") {
                        self.edit_description(index);
                    } else if selected.starts_with("Modificar prioridad") {
                        self.edit_priority(index);
                    } else if selected.starts_with("Marcar como") {
                        self.toggle_completion(index);
                    } else if selected == "Eliminar nota" {
                        if self.delete_note(index) {
                            break; // Volver al menu principal tras eliminar
                        }
                    } else if selected == "Volver" {
                        break;
                    }
                }
                Err(_) => {
                    break; // Escape/Ctrl+C vuelve al menu principal
                }
            }
        }
    }

    fn edit_title(&mut self, index: usize) {
        let current = &self.notes[index].title;
        let result = Text::new("Nuevo titulo:").with_default(current).prompt();

        match result {
            Ok(new_title) => {
                if new_title.trim().is_empty() {
                    println!("El titulo no puede estar vacio.");
                    return;
                }
                self.notes[index].title = new_title.trim().to_string();
                if let Err(e) = self.write_notes_savedata(None) {
                    println!("Error al guardar: {}", e);
                } else {
                    println!("Titulo actualizado.");
                }
            }
            Err(_) => println!("Edicion cancelada."),
        }
    }

    fn edit_description(&mut self, index: usize) {
        let current = self.notes[index].description.as_deref().unwrap_or("");
        let result = Text::new("Nueva descripcion:")
            .with_default(current)
            .prompt();

        match result {
            Ok(new_desc) => {
                self.notes[index].description = if new_desc.trim().is_empty() {
                    None
                } else {
                    Some(new_desc.trim().to_string())
                };
                if let Err(e) = self.write_notes_savedata(None) {
                    println!("Error al guardar: {}", e);
                } else {
                    println!("Descripcion actualizada.");
                }
            }
            Err(_) => println!("Edicion cancelada."),
        }
    }

    fn edit_priority(&mut self, index: usize) {
        let priorities = Priority::all();
        let result = Select::new("Nueva prioridad:", priorities).prompt();

        match result {
            Ok(new_priority) => {
                self.notes[index].priority = new_priority;
                if let Err(e) = self.write_notes_savedata(None) {
                    println!("Error al guardar: {}", e);
                } else {
                    println!("Prioridad actualizada.");
                }
            }
            Err(_) => println!("Edicion cancelada."),
        }
    }

    fn toggle_completion(&mut self, index: usize) {
        self.notes[index].toggle_completion();
        let status = if self.notes[index].completed {
            "completada"
        } else {
            "pendiente"
        };
        if let Err(e) = self.write_notes_savedata(None) {
            println!("Error al guardar: {}", e);
        } else {
            println!("Nota marcada como {}.", status);
        }
    }

    fn delete_note(&mut self, index: usize) -> bool {
        let result = Confirm::new("Seguro que deseas eliminar esta nota?")
            .with_default(false)
            .prompt();

        match result {
            Ok(true) => {
                let removed = self.notes.remove(index);
                if let Err(e) = self.write_notes_savedata(None) {
                    println!("Error al guardar: {}", e);
                } else {
                    println!("Nota '{}' eliminada.", removed.title);
                }
                true
            }
            Ok(false) => {
                println!("Eliminacion cancelada.");
                false
            }
            Err(_) => {
                println!("Eliminacion cancelada.");
                false
            }
        }
    }

    fn read_notes_savedata(&self) -> Result<Vec<Note>, Box<dyn Error>> {
        let home = home_dir().unwrap();
        let filesystem_path = home.join("tododnd.yaml");

        let contents = fs::read_to_string(filesystem_path)?;

        let notes: Vec<Note> = serde_yaml::from_str(&contents)?;
        Ok(notes)
    }

    fn write_notes_savedata(&self, notes: Option<Vec<Note>>) -> Result<(), Box<dyn Error>> {
        let notes_to_write = notes.as_ref().unwrap_or(&self.notes);

        let home = home_dir().ok_or("Could not find home directory")?;
        let filesystem_path = home.join("tododnd.yaml");

        let yaml = serde_yaml::to_string(notes_to_write)?;
        fs::write(filesystem_path, yaml)?;

        Ok(())
    }

    fn print_current_notes(&self) {
        println!();
        if self.notes.is_empty() {
            println!("No cuentas con notas! Crea una para empezar");
        } else {
            println!("--- Tus notas ---");
            for (index, note) in self.notes.iter().enumerate() {
                println!("  #{}: {}", index + 1, note);
            }
        }
        println!();
    }
}
