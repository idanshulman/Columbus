pub mod fs_manager;
pub mod pal;

use crate::fs_manager::FsManager;
use slint::{Image, Model, SharedPixelBuffer, SharedString, VecModel};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

slint::include_modules!();

fn read_directory(path: &str) -> Vec<FileInfo> {
    let mut files = Vec::new();
    let path = Path::new(path);

    if path.exists()
        && path.is_dir()
        && let Ok(entries) = std::fs::read_dir(path)
    {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let is_dir = entry.path().is_dir();
            let full_path = entry.path().to_string_lossy().to_string();

            files.push(FileInfo {
                name: SharedString::from(name),
                is_dir,
                path: SharedString::from(full_path),
                has_icon: false,
                icon: Image::default(),
            });
        }
    }

    // Sort: directories first, then files alphabetically
    files.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.name.cmp(&b.name)));

    files
}

fn request_icons_for_pane(
    fs_manager: Arc<FsManager>,
    window_weak: slint::Weak<MainWindow>,
    pane_index: usize,
    files: Vec<FileInfo>,
) {
    for (i, file_info) in files.iter().enumerate() {
        let path = PathBuf::from(file_info.path.as_str());
        let window_weak_clone = window_weak.clone();

        fs_manager.request_icon(path, move |icon_opt| {
            if let Some(icon) = icon_opt {
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(window) = window_weak_clone.upgrade() {
                        let panes = window.get_panes();
                        if let Some(pane) = panes.row_data(pane_index)
                            && let Some(mut file) = pane.files.row_data(i)
                        {
                            let buffer = SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                                icon.as_raw(),
                                icon.width(),
                                icon.height(),
                            );
                            file.icon = Image::from_rgba8(buffer);
                            file.has_icon = true;
                            pane.files.set_row_data(i, file);
                        }
                    }
                });
            }
        });
    }
}

fn create_initial_pane() -> PaneState {
    let home_dir = std::env::var("USERPROFILE")
        .or_else(|_| std::env::var("HOME"))
        .unwrap_or_else(|_| "C:\\".to_string());

    let initial_files = read_directory(&home_dir);
    let files_model = Rc::new(VecModel::from(initial_files));

    PaneState {
        current_path: SharedString::from(home_dir),
        files: files_model.into(),
    }
}

fn main() {
    let main_window = MainWindow::new().unwrap();
    let fs_manager = Arc::new(FsManager::new(4));

    let initial_pane = create_initial_pane();
    let panes_model = Rc::new(VecModel::from(vec![initial_pane]));
    main_window.set_panes(panes_model.clone().into());

    // Request icons for initial pane
    if let Some(pane) = panes_model.row_data(0) {
        let files_vec = read_directory(&pane.current_path); // read_directory returns Vec<FileInfo> we can use for length
        request_icons_for_pane(Arc::clone(&fs_manager), main_window.as_weak(), 0, files_vec);
    }

    let panes_model_clone = panes_model.clone();
    let fs_manager_clone1 = Arc::clone(&fs_manager);
    let window_weak1 = main_window.as_weak();
    main_window.on_open_folder(move |pane_index, new_path| {
        let new_path_str = new_path.as_str();
        let new_files = read_directory(new_path_str);
        let files_model = Rc::new(VecModel::from(new_files.clone()));

        let updated_pane = PaneState {
            current_path: SharedString::from(new_path_str),
            files: files_model.into(),
        };

        panes_model_clone.set_row_data(pane_index as usize, updated_pane);

        request_icons_for_pane(
            Arc::clone(&fs_manager_clone1),
            window_weak1.clone(),
            pane_index as usize,
            new_files,
        );
    });

    let panes_model_clone2 = panes_model.clone();
    let fs_manager_clone2 = Arc::clone(&fs_manager);
    let window_weak2 = main_window.as_weak();
    main_window.on_add_split_view(move || {
        // Add a new pane starting at the same path as the first pane, or home if empty
        let path = if panes_model_clone2.row_count() > 0 {
            panes_model_clone2
                .row_data(0)
                .unwrap()
                .current_path
                .to_string()
        } else {
            std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\".to_string())
        };

        let new_files = read_directory(&path);
        let files_model = Rc::new(VecModel::from(new_files.clone()));

        let new_pane = PaneState {
            current_path: SharedString::from(path),
            files: files_model.into(),
        };

        panes_model_clone2.push(new_pane);
        let new_index = panes_model_clone2.row_count() - 1;

        request_icons_for_pane(
            Arc::clone(&fs_manager_clone2),
            window_weak2.clone(),
            new_index,
            new_files,
        );
    });

    main_window.run().unwrap();
}
