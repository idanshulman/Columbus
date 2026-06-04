pub mod pal;
pub mod fs_manager;

use slint::{Model, SharedString, VecModel};
use std::rc::Rc;
use std::path::Path;

slint::include_modules!();

fn read_directory(path: &str) -> Vec<FileInfo> {
    let mut files = Vec::new();
    let path = Path::new(path);

    if path.exists() && path.is_dir() {
        if let Ok(entries) = std::fs::read_dir(path) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                let is_dir = entry.path().is_dir();
                let full_path = entry.path().to_string_lossy().to_string();

                files.push(FileInfo {
                    name: SharedString::from(name),
                    is_dir,
                    path: SharedString::from(full_path),
                });
            }
        }
    }

    // Sort: directories first, then files alphabetically
    files.sort_by(|a, b| {
        b.is_dir.cmp(&a.is_dir).then_with(|| a.name.cmp(&b.name))
    });

    files
}

fn create_initial_pane() -> PaneState {
    let home_dir = std::env::var("USERPROFILE")
        .or_else(|_| std::env::var("HOME"))
        .unwrap_or_else(|_| "C:\\".to_string());
        
    let initial_files = read_directory(&home_dir);
    
    PaneState {
        current_path: SharedString::from(home_dir),
        files: Rc::new(VecModel::from(initial_files)).into(),
    }
}

fn main() {
    let main_window = MainWindow::new().unwrap();

    let initial_pane = create_initial_pane();
    let panes_model = Rc::new(VecModel::from(vec![initial_pane]));
    main_window.set_panes(panes_model.clone().into());

    let panes_model_clone = panes_model.clone();
    main_window.on_open_folder(move |pane_index, new_path| {
        let new_path_str = new_path.as_str();
        let new_files = read_directory(new_path_str);
        
        let updated_pane = PaneState {
            current_path: SharedString::from(new_path_str),
            files: Rc::new(VecModel::from(new_files)).into(),
        };

        panes_model_clone.set_row_data(pane_index as usize, updated_pane);
    });

    let panes_model_clone2 = panes_model.clone();
    main_window.on_add_split_view(move || {
        // Add a new pane starting at the same path as the first pane, or home if empty
        let path = if panes_model_clone2.row_count() > 0 {
            panes_model_clone2.row_data(0).unwrap().current_path.to_string()
        } else {
            std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\".to_string())
        };

        let new_files = read_directory(&path);
        let new_pane = PaneState {
            current_path: SharedString::from(path),
            files: Rc::new(VecModel::from(new_files)).into(),
        };

        panes_model_clone2.push(new_pane);
    });

    main_window.run().unwrap();
}
