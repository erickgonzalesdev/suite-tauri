use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy)]
pub struct AppSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub path: &'static str,
    pub port: u16,
    pub data_name: &'static str,
}

pub fn catalog() -> [AppSpec; 4] {
    [
        AppSpec {
            id: "lessorg",
            name: "lessorg",
            path: "/lessorg",
            port: 8091,
            data_name: "org",
        },
        AppSpec {
            id: "website-builder",
            name: "Northline",
            path: "/website-builder",
            port: 8092,
            data_name: "sites",
        },
        AppSpec {
            id: "trainer",
            name: "trainer",
            path: "/trainer",
            port: 8093,
            data_name: "trainer.json",
        },
        AppSpec {
            id: "grid-synth",
            name: "grid-synth",
            path: "/grid-synth",
            port: 8094,
            data_name: "songs",
        },
    ]
}

pub fn find(id: &str) -> Option<AppSpec> {
    catalog().into_iter().find(|app| app.id == id || (id == "northline" && app.id == "website-builder"))
}

pub fn requested_app() -> Option<String> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--app" {
            return args.next().and_then(|id| find(&id).map(|app| app.id.to_string()));
        }
    }
    std::env::var("SUITE_APP")
        .ok()
        .and_then(|id| find(id.trim()).map(|app| app.id.to_string()))
}

pub fn legacy_dir() -> PathBuf {
    if let Ok(path) = std::env::var("SUITE_DATA") {
        return PathBuf::from(path);
    }
    suite_home()
}

pub fn app_dir(id: &str) -> PathBuf {
    if let Ok(path) = std::env::var("SUITE_DATA") {
        return PathBuf::from(path).join(id);
    }
    suite_home().join(id)
}

pub fn prepare_data(id: &str) -> std::io::Result<PathBuf> {
    let dest = app_dir(id);
    migrate(&legacy_dir(), &dest, id)?;
    fs::create_dir_all(&dest)?;
    Ok(dest)
}

pub fn migrate(legacy: &Path, dest: &Path, id: &str) -> std::io::Result<()> {
    let Some(app) = find(id) else {
        return Ok(());
    };
    if dest_has_data(dest) {
        return Ok(());
    }
    let from = legacy.join(app.data_name);
    if !from.exists() {
        return Ok(());
    }
    fs::create_dir_all(dest)?;
    copy_path(&from, &dest.join(app.data_name))
}

fn dest_has_data(dest: &Path) -> bool {
    let Ok(entries) = fs::read_dir(dest) else {
        return false;
    };
    entries.flatten().next().is_some()
}

fn suite_home() -> PathBuf {
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home).join(".local/share/suite");
    }
    PathBuf::from("data")
}

fn copy_path(from: &Path, to: &Path) -> std::io::Result<()> {
    if from.is_dir() {
        fs::create_dir_all(to)?;
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            copy_path(&entry.path(), &to.join(entry.file_name()))?;
        }
        Ok(())
    } else {
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(from, to)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_one_app_and_leaves_the_suite_directory() {
        let root = tempfile::tempdir().unwrap();
        let legacy = root.path().join("suite");
        fs::create_dir_all(legacy.join("songs")).unwrap();
        fs::create_dir_all(legacy.join("org")).unwrap();
        fs::write(legacy.join("songs/current.json"), "{\"name\":\"kept\"}").unwrap();
        fs::write(legacy.join("org/index.org"), "* kept\n").unwrap();
        let dest = root.path().join("suite/grid-synth");
        migrate(&legacy, &dest, "grid-synth").unwrap();
        assert_eq!(
            fs::read_to_string(dest.join("songs/current.json")).unwrap(),
            "{\"name\":\"kept\"}"
        );
        assert!(!dest.join("org").exists());
        assert!(legacy.join("songs/current.json").is_file());
        assert!(legacy.join("org/index.org").is_file());
        fs::write(dest.join("songs/current.json"), "{\"name\":\"changed\"}").unwrap();
        migrate(&legacy, &dest, "grid-synth").unwrap();
        assert_eq!(
            fs::read_to_string(dest.join("songs/current.json")).unwrap(),
            "{\"name\":\"changed\"}"
        );
    }
}
