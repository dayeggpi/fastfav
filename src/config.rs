use std::fs;
use std::path::PathBuf;

#[derive(Clone, Debug, Default)]
pub struct Entry {
    pub name: String,
    pub path: String,
    pub admin: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Config {
    pub win_startup: bool,
    pub entries: Vec<Entry>,
}

fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn config_path() -> PathBuf {
    exe_dir().join("config.ini")
}

impl Config {
    pub fn load() -> Config {
        let path = config_path();
        let text = match fs::read_to_string(&path) {
            Ok(t) => t,
            Err(_) => return Config::default(),
        };

        let mut cfg = Config::default();
        let mut section = String::new();
        let mut names: Vec<(usize, String)> = Vec::new();
        let mut paths: Vec<(usize, String)> = Vec::new();
        let mut admins: Vec<(usize, bool)> = Vec::new();

        for raw_line in text.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                section = line[1..line.len() - 1].trim().to_lowercase();
                continue;
            }
            let Some(eq) = line.find('=') else { continue };
            let key = line[..eq].trim();
            let value = line[eq + 1..].trim();

            match section.as_str() {
                "settings" => {
                    if key.eq_ignore_ascii_case("win_startup") {
                        cfg.win_startup = value == "1" || value.eq_ignore_ascii_case("true");
                    }
                }
                "entries" => {
                    if let Some(idx_str) = key.strip_suffix(".name") {
                        if let Ok(idx) = idx_str.parse::<usize>() {
                            names.push((idx, value.to_string()));
                        }
                    } else if let Some(idx_str) = key.strip_suffix(".path") {
                        if let Ok(idx) = idx_str.parse::<usize>() {
                            paths.push((idx, value.to_string()));
                        }
                    } else if let Some(idx_str) = key.strip_suffix(".admin") {
                        if let Ok(idx) = idx_str.parse::<usize>() {
                            admins.push((idx, value == "1" || value.eq_ignore_ascii_case("true")));
                        }
                    }
                }
                _ => {}
            }
        }

        names.sort_by_key(|(i, _)| *i);
        paths.sort_by_key(|(i, _)| *i);
        for (i, name) in names {
            let path = paths
                .iter()
                .find(|(pi, _)| *pi == i)
                .map(|(_, p)| p.clone())
                .unwrap_or_default();
            let admin = admins
                .iter()
                .find(|(ai, _)| *ai == i)
                .map(|(_, a)| *a)
                .unwrap_or(false);
            cfg.entries.push(Entry { name, path, admin });
        }

        cfg
    }

    pub fn save(&self) {
        let mut out = String::new();
        out.push_str("[settings]\n");
        out.push_str(&format!("win_startup={}\n\n", if self.win_startup { 1 } else { 0 }));

        out.push_str("[entries]\n");
        out.push_str(&format!("count={}\n", self.entries.len()));
        for (i, e) in self.entries.iter().enumerate() {
            out.push_str(&format!("{}.name={}\n", i, e.name));
            out.push_str(&format!("{}.path={}\n", i, e.path));
            out.push_str(&format!("{}.admin={}\n", i, if e.admin { 1 } else { 0 }));
        }

        let _ = fs::write(config_path(), out);
    }
}
