#![windows_subsystem = "windows"]

extern crate native_windows_gui as nwg;

mod config;
mod startup;

use config::{Config, Entry};
use std::cell::RefCell;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::process::Command;
use std::ptr;
use std::rc::Rc;

const APP_TITLE: &str = "FastFav";
const VERSION: &str = "0.1.0";

pub struct App {
    // Tray
    message_window: nwg::MessageWindow,
    icon: nwg::Icon,
    tray: nwg::TrayNotification,
    tray_menu: nwg::Menu,
    entry_items: RefCell<Vec<nwg::MenuItem>>,
    tray_sep: RefCell<Option<nwg::MenuSeparator>>,
    more_item: RefCell<Option<nwg::MenuItem>>,
    close_item: RefCell<Option<nwg::MenuItem>>,

    // More window
    more_window: nwg::Window,
    tabs: nwg::TabsContainer,
    tab_manage: nwg::Tab,
    tab_settings: nwg::Tab,
    tab_about: nwg::Tab,

    // Manage tab
    list: nwg::ListView,
    lbl_name: nwg::Label,
    name_input: nwg::TextInput,
    lbl_path: nwg::Label,
    path_input: nwg::TextInput,
    btn_browse: nwg::Button,
    chk_admin: nwg::CheckBox,
    btn_add: nwg::Button,
    btn_update: nwg::Button,
    btn_delete: nwg::Button,
    btn_move_up: nwg::Button,
    btn_move_down: nwg::Button,
    file_dialog: nwg::FileDialog,
    selected: RefCell<Option<usize>>,

    // Settings tab
    chk_startup: nwg::CheckBox,

    // About tab
    lbl_author: nwg::Label,
    lbl_website: nwg::Label,
    lbl_version: nwg::Label,

    config: RefCell<Config>,
}

impl Default for App {
    fn default() -> Self {
        App {
            message_window: Default::default(),
            icon: Default::default(),
            tray: Default::default(),
            tray_menu: Default::default(),
            entry_items: Default::default(),
            tray_sep: Default::default(),
            more_item: Default::default(),
            close_item: Default::default(),

            more_window: Default::default(),
            tabs: Default::default(),
            tab_manage: Default::default(),
            tab_settings: Default::default(),
            tab_about: Default::default(),

            list: Default::default(),
            lbl_name: Default::default(),
            name_input: Default::default(),
            lbl_path: Default::default(),
            path_input: Default::default(),
            btn_browse: Default::default(),
            chk_admin: Default::default(),
            btn_add: Default::default(),
            btn_update: Default::default(),
            btn_delete: Default::default(),
            btn_move_up: Default::default(),
            btn_move_down: Default::default(),
            file_dialog: Default::default(),
            selected: RefCell::new(None),

            chk_startup: Default::default(),

            lbl_author: Default::default(),
            lbl_website: Default::default(),
            lbl_version: Default::default(),

            config: RefCell::new(Config::load()),
        }
    }
}

impl App {
    fn build() -> Result<Rc<App>, nwg::NwgError> {
        let mut app = App::default();

        let embed = nwg::EmbedResource::load(None)?;
        nwg::Icon::builder()
            .source_embed(Some(&embed))
            .source_embed_str(Some("APPICON"))
            .build(&mut app.icon)?;

        nwg::MessageWindow::builder().build(&mut app.message_window)?;

        nwg::TrayNotification::builder()
            .parent(&app.message_window)
            .icon(Some(&app.icon))
            .tip(Some(APP_TITLE))
            .build(&mut app.tray)?;

        nwg::Menu::builder()
            .popup(true)
            .parent(&app.message_window)
            .build(&mut app.tray_menu)?;

        // More window (hidden until requested)
        nwg::Window::builder()
            .size((520, 400))
            .position((300, 300))
            .title("FastFav - More")
            .icon(Some(&app.icon))
            .flags(nwg::WindowFlags::WINDOW | nwg::WindowFlags::MINIMIZE_BOX)
            .build(&mut app.more_window)?;
        app.more_window.set_visible(false);

        nwg::TabsContainer::builder()
            .parent(&app.more_window)
            .position((6, 6))
            .size((500, 388))
            .build(&mut app.tabs)?;

        nwg::Tab::builder()
            .text("Manage")
            .parent(&app.tabs)
            .build(&mut app.tab_manage)?;
        nwg::Tab::builder()
            .text("Settings")
            .parent(&app.tabs)
            .build(&mut app.tab_settings)?;
        nwg::Tab::builder()
            .text("About")
            .parent(&app.tabs)
            .build(&mut app.tab_about)?;

        // --- Manage tab ---
        nwg::ListView::builder()
            .parent(&app.tab_manage)
            .position((10, 10))
            .size((480, 195))
            .list_style(nwg::ListViewStyle::Detailed)
            .ex_flags(nwg::ListViewExFlags::FULL_ROW_SELECT | nwg::ListViewExFlags::GRID)
            .build(&mut app.list)?;
        app.list.insert_column(nwg::InsertListViewColumn {
            index: Some(0),
            fmt: None,
            width: Some(145),
            text: Some("Name".into()),
        });
        app.list.insert_column(nwg::InsertListViewColumn {
            index: Some(1),
            fmt: None,
            width: Some(270),
            text: Some("Path".into()),
        });
        app.list.insert_column(nwg::InsertListViewColumn {
            index: Some(2),
            fmt: None,
            width: Some(60),
            text: Some("Admin".into()),
        });
        app.list.set_headers_enabled(true);

        nwg::Label::builder()
            .text("Name:")
            .parent(&app.tab_manage)
            .position((10, 218))
            .size((50, 20))
            .build(&mut app.lbl_name)?;
        nwg::TextInput::builder()
            .parent(&app.tab_manage)
            .position((65, 215))
            .size((425, 24))
            .build(&mut app.name_input)?;

        nwg::Label::builder()
            .text("Path:")
            .parent(&app.tab_manage)
            .position((10, 248))
            .size((50, 20))
            .build(&mut app.lbl_path)?;
        nwg::TextInput::builder()
            .parent(&app.tab_manage)
            .position((65, 245))
            .size((345, 24))
            .build(&mut app.path_input)?;
        nwg::Button::builder()
            .text("Browse...")
            .parent(&app.tab_manage)
            .position((415, 244))
            .size((75, 26))
            .build(&mut app.btn_browse)?;

        nwg::CheckBox::builder()
            .text("Run as Administrator")
            .parent(&app.tab_manage)
            .position((65, 276))
            .size((200, 22))
            .build(&mut app.chk_admin)?;

        nwg::Button::builder()
            .text("Add")
            .parent(&app.tab_manage)
            .position((10, 306))
            .size((80, 28))
            .build(&mut app.btn_add)?;
        nwg::Button::builder()
            .text("Update")
            .parent(&app.tab_manage)
            .position((100, 306))
            .size((80, 28))
            .build(&mut app.btn_update)?;
        nwg::Button::builder()
            .text("Delete")
            .parent(&app.tab_manage)
            .position((190, 306))
            .size((80, 28))
            .build(&mut app.btn_delete)?;
        nwg::Button::builder()
            .text("Up")
            .parent(&app.tab_manage)
            .position((285, 306))
            .size((60, 28))
            .build(&mut app.btn_move_up)?;
        nwg::Button::builder()
            .text("Down")
            .parent(&app.tab_manage)
            .position((355, 306))
            .size((60, 28))
            .build(&mut app.btn_move_down)?;

        nwg::FileDialog::builder()
            .title("Select application")
            .action(nwg::FileDialogAction::Open)
            .filters("Executable(*.exe)|All Files(*.*)")
            .build(&mut app.file_dialog)?;

        // --- Settings tab ---
        nwg::CheckBox::builder()
            .text("Launch at Windows startup")
            .parent(&app.tab_settings)
            .position((10, 15))
            .size((300, 24))
            .build(&mut app.chk_startup)?;

        // --- About tab ---
        nwg::Label::builder()
            .text("Author: dayeggpi")
            .parent(&app.tab_about)
            .position((10, 15))
            .size((460, 20))
            .build(&mut app.lbl_author)?;
        nwg::Label::builder()
            .text("Website: https://github.com/dayeggpi/fastfav")
            .parent(&app.tab_about)
            .position((10, 40))
            .size((460, 20))
            .build(&mut app.lbl_website)?;
        nwg::Label::builder()
            .text(&format!("Version: {}", VERSION))
            .parent(&app.tab_about)
            .position((10, 65))
            .size((460, 20))
            .build(&mut app.lbl_version)?;

        let app = Rc::new(app);

        app.chk_startup
            .set_check_state(if app.config.borrow().win_startup {
                nwg::CheckBoxState::Checked
            } else {
                nwg::CheckBoxState::Unchecked
            });

        app.rebuild_tray_menu();
        app.refresh_list();

        // Tray / menu events
        let evt_app = Rc::downgrade(&app);
        nwg::full_bind_event_handler(&app.message_window.handle, move |evt, _data, handle| {
            if let Some(app) = evt_app.upgrade() {
                match evt {
                    nwg::Event::OnContextMenu => {
                        if handle == app.tray.handle {
                            app.show_tray_menu();
                        }
                    }
                    nwg::Event::OnMousePress(nwg::MousePressEvent::MousePressLeftUp) => {
                        if handle == app.tray.handle {
                            app.show_tray_menu();
                        }
                    }
                    nwg::Event::OnMenuItemSelected => {
                        app.on_menu_item(handle);
                    }
                    _ => {}
                }
            }
        });

        // More window / tabs events
        let evt_app = Rc::downgrade(&app);
        nwg::full_bind_event_handler(&app.more_window.handle, move |evt, evt_data, handle| {
            if let Some(app) = evt_app.upgrade() {
                match evt {
                    nwg::Event::OnWindowClose => {
                        if handle == app.more_window.handle {
                            if let nwg::EventData::OnWindowClose(data) = &evt_data {
                                data.close(false);
                            }
                            app.more_window.set_visible(false);
                        }
                    }
                    nwg::Event::OnButtonClick => {
                        if handle == app.btn_browse.handle {
                            app.browse();
                        } else if handle == app.btn_add.handle {
                            app.add_entry();
                        } else if handle == app.btn_update.handle {
                            app.update_entry();
                        } else if handle == app.btn_delete.handle {
                            app.delete_entry();
                        } else if handle == app.btn_move_up.handle {
                            app.move_entry_up();
                        } else if handle == app.btn_move_down.handle {
                            app.move_entry_down();
                        } else if handle == app.chk_startup.handle {
                            app.toggle_startup();
                        }
                    }
                    nwg::Event::OnListViewClick => {
                        if handle == app.list.handle {
                            if let Some(row) = app.list.selected_item() {
                                app.load_row(row);
                            }
                        }
                    }
                    _ => {}
                }
            }
        });

        Ok(app)
    }

    fn rebuild_tray_menu(&self) {
        *self.entry_items.borrow_mut() = Vec::new();
        *self.tray_sep.borrow_mut() = None;
        *self.more_item.borrow_mut() = None;
        *self.close_item.borrow_mut() = None;

        let cfg = self.config.borrow();
        let mut items = Vec::with_capacity(cfg.entries.len());
        for entry in cfg.entries.iter() {
            let mut item: nwg::MenuItem = Default::default();
            let _ = nwg::MenuItem::builder()
                .text(&entry.name)
                .parent(&self.tray_menu)
                .build(&mut item);
            items.push(item);
        }
        *self.entry_items.borrow_mut() = items;

        let mut sep: nwg::MenuSeparator = Default::default();
        let _ = nwg::MenuSeparator::builder().parent(&self.tray_menu).build(&mut sep);
        *self.tray_sep.borrow_mut() = Some(sep);

        let mut more: nwg::MenuItem = Default::default();
        let _ = nwg::MenuItem::builder()
            .text("More")
            .parent(&self.tray_menu)
            .build(&mut more);
        *self.more_item.borrow_mut() = Some(more);

        let mut close: nwg::MenuItem = Default::default();
        let _ = nwg::MenuItem::builder()
            .text("Close")
            .parent(&self.tray_menu)
            .build(&mut close);
        *self.close_item.borrow_mut() = Some(close);
    }

    fn show_tray_menu(&self) {
        let (x, y) = nwg::GlobalCursor::position();
        self.tray_menu.popup(x, y);
    }

    fn on_menu_item(&self, handle: nwg::ControlHandle) {
        for (i, item) in self.entry_items.borrow().iter().enumerate() {
            if handle == item.handle {
                self.launch(i);
                return;
            }
        }
        if let Some(more) = self.more_item.borrow().as_ref() {
            if handle == more.handle {
                self.show_more();
                return;
            }
        }
        if let Some(close) = self.close_item.borrow().as_ref() {
            if handle == close.handle {
                nwg::stop_thread_dispatch();
                return;
            }
        }
    }

    fn launch(&self, index: usize) {
        let (path, admin) = match self.config.borrow().entries.get(index) {
            Some(e) => (e.path.clone(), e.admin),
            None => return,
        };
        if admin {
            self.launch_as_admin(&path);
        } else if let Err(e) = Command::new(&path).spawn() {
            nwg::modal_error_message(
                &self.message_window,
                "FastFav",
                &format!("Could not launch \"{}\":\n{}", path, e),
            );
        }
    }

    fn launch_as_admin(&self, path: &str) {
        let verb: Vec<u16> = OsStr::new("runas").encode_wide().chain(std::iter::once(0)).collect();
        let file: Vec<u16> = OsStr::new(path).encode_wide().chain(std::iter::once(0)).collect();
        unsafe {
            winapi::um::shellapi::ShellExecuteW(
                ptr::null_mut(),
                verb.as_ptr(),
                file.as_ptr(),
                ptr::null(),
                ptr::null(),
                winapi::um::winuser::SW_SHOWDEFAULT as i32,
            );
        }
    }

    fn show_more(&self) {
        self.more_window.set_visible(true);
        self.more_window.set_focus();
    }

    fn refresh_list(&self) {
        self.list.clear();
        let cfg = self.config.borrow();
        for entry in cfg.entries.iter() {
            self.list.insert_items_row(
                None,
                &[
                    entry.name.as_str(),
                    entry.path.as_str(),
                    if entry.admin { "Yes" } else { "" },
                ],
            );
        }
        *self.selected.borrow_mut() = None;
    }

    fn load_row(&self, row: usize) {
        let cfg = self.config.borrow();
        if let Some(entry) = cfg.entries.get(row) {
            self.name_input.set_text(&entry.name);
            self.path_input.set_text(&entry.path);
            self.chk_admin.set_check_state(if entry.admin {
                nwg::CheckBoxState::Checked
            } else {
                nwg::CheckBoxState::Unchecked
            });
            *self.selected.borrow_mut() = Some(row);
        }
    }

    fn browse(&self) {
        if self.file_dialog.run(Some(&self.more_window)) {
            if let Ok(path) = self.file_dialog.get_selected_item() {
                self.path_input.set_text(&path.to_string_lossy());
            }
        }
    }

    fn add_entry(&self) {
        let name = self.name_input.text();
        let path = self.path_input.text();
        if name.trim().is_empty() || path.trim().is_empty() {
            nwg::modal_error_message(&self.more_window, "FastFav", "Name and path are required.");
            return;
        }
        let admin = self.chk_admin.check_state() == nwg::CheckBoxState::Checked;
        {
            let mut cfg = self.config.borrow_mut();
            cfg.entries.push(Entry {
                name: name.trim().to_string(),
                path: path.trim().to_string(),
                admin,
            });
            cfg.save();
        }
        self.name_input.set_text("");
        self.path_input.set_text("");
        self.chk_admin.set_check_state(nwg::CheckBoxState::Unchecked);
        self.refresh_list();
        self.rebuild_tray_menu();
    }

    fn update_entry(&self) {
        let idx = match *self.selected.borrow() {
            Some(i) => i,
            None => {
                nwg::modal_error_message(&self.more_window, "FastFav", "Select an entry to update first.");
                return;
            }
        };
        let name = self.name_input.text();
        let path = self.path_input.text();
        if name.trim().is_empty() || path.trim().is_empty() {
            nwg::modal_error_message(&self.more_window, "FastFav", "Name and path are required.");
            return;
        }
        let admin = self.chk_admin.check_state() == nwg::CheckBoxState::Checked;
        {
            let mut cfg = self.config.borrow_mut();
            if let Some(entry) = cfg.entries.get_mut(idx) {
                entry.name = name.trim().to_string();
                entry.path = path.trim().to_string();
                entry.admin = admin;
            }
            cfg.save();
        }
        self.refresh_list();
        self.rebuild_tray_menu();
    }

    fn delete_entry(&self) {
        let idx = match *self.selected.borrow() {
            Some(i) => i,
            None => {
                nwg::modal_error_message(&self.more_window, "FastFav", "Select an entry to delete first.");
                return;
            }
        };
        {
            let mut cfg = self.config.borrow_mut();
            if idx < cfg.entries.len() {
                cfg.entries.remove(idx);
            }
            cfg.save();
        }
        self.name_input.set_text("");
        self.path_input.set_text("");
        self.chk_admin.set_check_state(nwg::CheckBoxState::Unchecked);
        self.refresh_list();
        self.rebuild_tray_menu();
    }

    fn move_entry_up(&self) {
        let idx = match *self.selected.borrow() {
            Some(i) if i > 0 => i,
            _ => return,
        };
        {
            let mut cfg = self.config.borrow_mut();
            cfg.entries.swap(idx, idx - 1);
            cfg.save();
        }
        self.refresh_list();
        self.rebuild_tray_menu();
        self.list.select_item(idx - 1, true);
        self.load_row(idx - 1);
    }

    fn move_entry_down(&self) {
        let idx = match *self.selected.borrow() {
            Some(i) => i,
            None => return,
        };
        {
            let mut cfg = self.config.borrow_mut();
            if idx + 1 >= cfg.entries.len() {
                return;
            }
            cfg.entries.swap(idx, idx + 1);
            cfg.save();
        }
        self.refresh_list();
        self.rebuild_tray_menu();
        self.list.select_item(idx + 1, true);
        self.load_row(idx + 1);
    }

    fn toggle_startup(&self) {
        let enable = self.chk_startup.check_state() == nwg::CheckBoxState::Checked;
        if let Err(e) = startup::set_enabled(enable) {
            nwg::modal_error_message(
                &self.more_window,
                "FastFav",
                &format!("Could not update Windows startup:\n{}", e),
            );
            self.chk_startup.set_check_state(if enable {
                nwg::CheckBoxState::Unchecked
            } else {
                nwg::CheckBoxState::Checked
            });
            return;
        }
        let mut cfg = self.config.borrow_mut();
        cfg.win_startup = enable;
        cfg.save();
    }
}

fn main() {
    nwg::init().expect("Failed to init Native Windows GUI");
    let _app = App::build().expect("Failed to build FastFav UI");
    nwg::dispatch_thread_events();
}
