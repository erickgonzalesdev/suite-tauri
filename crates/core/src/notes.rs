use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    pub id: String,
    pub title: String,
    pub body: String,
    pub updated_at: i64,
}

#[derive(Debug, Deserialize)]
pub struct Draft {
    pub title: String,
    pub body: String,
}

pub struct Store {
    path: PathBuf,
}

impl Store {
    pub fn open(dir: impl AsRef<Path>) -> rusqlite::Result<Self> {
        fs::create_dir_all(dir.as_ref()).ok();
        let path = dir.as_ref().join("suite.sqlite");
        let store = Self { path };
        store.migrate()?;
        Ok(store)
    }

    pub fn data_dir() -> PathBuf {
        if let Ok(path) = std::env::var("SUITE_DATA") {
            return PathBuf::from(path);
        }
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join(".local/share/suite");
        }
        PathBuf::from("data")
    }

    fn connect(&self) -> rusqlite::Result<Connection> {
        Connection::open(&self.path)
    }

    fn migrate(&self) -> rusqlite::Result<()> {
        self.connect()?.execute_batch(
            "CREATE TABLE IF NOT EXISTS notes (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                body TEXT NOT NULL,
                updated_at INTEGER NOT NULL
            );",
        )
    }

    pub fn list(&self) -> rusqlite::Result<Vec<Note>> {
        let conn = self.connect()?;
        let mut stmt = conn.prepare(
            "SELECT id, title, body, updated_at FROM notes ORDER BY updated_at DESC, title ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(Note {
                id: row.get(0)?,
                title: row.get(1)?,
                body: row.get(2)?,
                updated_at: row.get(3)?,
            })
        })?;
        rows.collect()
    }

    pub fn get(&self, id: &str) -> rusqlite::Result<Option<Note>> {
        let conn = self.connect()?;
        let mut stmt =
            conn.prepare("SELECT id, title, body, updated_at FROM notes WHERE id = ?1")?;
        let mut rows = stmt.query(params![id])?;
        if let Some(row) = rows.next()? {
            Ok(Some(Note {
                id: row.get(0)?,
                title: row.get(1)?,
                body: row.get(2)?,
                updated_at: row.get(3)?,
            }))
        } else {
            Ok(None)
        }
    }

    pub fn create(&self, draft: &Draft) -> rusqlite::Result<Note> {
        let note = Note {
            id: uuid::Uuid::new_v4().simple().to_string(),
            title: clean_title(&draft.title),
            body: draft.body.clone(),
            updated_at: now(),
        };
        self.connect()?.execute(
            "INSERT INTO notes (id, title, body, updated_at) VALUES (?1, ?2, ?3, ?4)",
            params![note.id, note.title, note.body, note.updated_at],
        )?;
        self.write_markdown(&note)?;
        Ok(note)
    }

    pub fn update(&self, id: &str, draft: &Draft) -> rusqlite::Result<Option<Note>> {
        let Some(mut note) = self.get(id)? else {
            return Ok(None);
        };
        note.title = clean_title(&draft.title);
        note.body = draft.body.clone();
        note.updated_at = now();
        self.connect()?.execute(
            "UPDATE notes SET title = ?2, body = ?3, updated_at = ?4 WHERE id = ?1",
            params![note.id, note.title, note.body, note.updated_at],
        )?;
        self.write_markdown(&note)?;
        Ok(Some(note))
    }

    pub fn delete(&self, id: &str) -> rusqlite::Result<bool> {
        let changed = self
            .connect()?
            .execute("DELETE FROM notes WHERE id = ?1", params![id])?;
        let file = self.markdown_path(id);
        if file.exists() {
            let _ = fs::remove_file(file);
        }
        Ok(changed > 0)
    }

    fn markdown_path(&self, id: &str) -> PathBuf {
        self.path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("notes")
            .join(format!("{id}.md"))
    }

    fn write_markdown(&self, note: &Note) -> rusqlite::Result<()> {
        let path = self.markdown_path(&note.id);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).ok();
        }
        let text = format!("# {}\n\n{}\n", note.title, note.body);
        fs::write(path, text).map_err(|err| rusqlite::Error::ToSqlConversionFailure(Box::new(err)))?;
        Ok(())
    }
}

fn clean_title(title: &str) -> String {
    let title = title.trim();
    if title.is_empty() {
        "Untitled".to_string()
    } else {
        title.to_string()
    }
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_round_trip_and_leave_markdown() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path()).unwrap();
        let created = store
            .create(&Draft {
                title: "  ".into(),
                body: "A plain note.".into(),
            })
            .unwrap();
        assert_eq!(created.title, "Untitled");
        let listed = store.list().unwrap();
        assert_eq!(listed.len(), 1);
        let updated = store
            .update(
                &created.id,
                &Draft {
                    title: "Desk".into(),
                    body: "Edited.".into(),
                },
            )
            .unwrap()
            .unwrap();
        assert_eq!(updated.title, "Desk");
        let markdown = fs::read_to_string(dir.path().join("notes").join(format!("{}.md", created.id))).unwrap();
        assert!(markdown.contains("# Desk"));
        assert!(store.delete(&created.id).unwrap());
        assert!(store.list().unwrap().is_empty());
    }
}
