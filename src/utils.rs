use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write};
use std::path::Path;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Todo {
    pub id: u64,
    pub title: String,
    pub description: Option<String>,
    pub done: bool,
}

#[allow(dead_code)]
const DEFAULT_JSON: &str = "[]";

/// Ensure file exists; if not, create with empty JSON array `[]`.
pub fn ensure_file_exists<P: AsRef<Path>>(path: P) -> io::Result<()> {
    let path = path.as_ref();
    if !path.exists() {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?
        }
        let mut f = fs::File::create(path)?;
        f.write_all(DEFAULT_JSON.as_bytes())?;
        f.sync_all()?;
    }
    Ok(())
}

/// Load todos from file. Assumes file exists (call ensure_file_exists first).
pub fn load_todos<P: AsRef<Path>>(path: P) -> Result<Vec<Todo>, Box<dyn std::error::Error>> {
    let s = fs::read_to_string(path)?;
    let todos: Vec<Todo> = serde_json::from_str(&s)?;
    Ok(todos)
}

/// Save todos atomically: write to temp file then rename.
pub fn save_todos_atomic<P: AsRef<Path>>(
    path: P,
    todos: &[Todo],
) -> Result<(), Box<dyn std::error::Error>> {
    let path = path.as_ref();
    let parent = path.parent().ok_or("path has no parent")?;
    let tmp = parent.join(format!(
        ".{}.tmp",
        path.file_name().unwrap().to_string_lossy()
    ));
    let json = serde_json::to_string_pretty(todos)?;
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(json.as_bytes())?;
        f.sync_all()?;
    }
    fs::rename(tmp, path)?;
    Ok(())
}

/// Add a new todo.
#[allow(clippy::uninlined_format_args)]
pub fn add_todo<P: AsRef<Path>>(
    path: P,
    title: impl Into<String>,
    description: Option<impl Into<String>>,
) -> Result<Todo, Box<dyn std::error::Error>> {
    ensure_file_exists(&path)?;
    let mut todos = load_todos(&path)?;
    let next_id = todos
        .iter()
        .map(|t| t.id)
        .max()
        .unwrap_or(0)
        .saturating_add(1);
    let todo = Todo {
        id: next_id,
        title: title.into(),
        description: description.map(|d| d.into()),
        done: false,
    };
    todos.push(todo.clone());
    save_todos_atomic(path, &todos)?;
    Ok(todo)
}

/// Edit an existing todo's title/description (fields that are None are left unchanged).
#[allow(dead_code)]
#[allow(clippy::uninlined_format_args)]
pub fn edit_todo<P: AsRef<Path>>(
    path: P,
    id: u64,
    new_title: Option<String>,
    new_description: Option<Option<String>>,
) -> Result<Todo, Box<dyn std::error::Error>> {
    ensure_file_exists(&path)?;
    let mut todos = load_todos(&path)?;
    let mut found = None;
    for t in &mut todos {
        if t.id == id {
            if let Some(nt) = new_title.as_ref() {
                t.title = nt.into();
            }
            if let Some(nd) = &new_description {
                match nd {
                    Some(s) => t.description = Some(s.into()),
                    None => t.description = None,
                }
            }
            found = Some(t.clone());
            break;
        }
    }
    let found = found.ok_or_else(|| format!("todo with id {} not found", id))?;
    save_todos_atomic(path, &todos)?;
    Ok(found)
}

/// Toggle done state (true <-> false)
#[allow(clippy::uninlined_format_args)]
pub fn toggle_done<P: AsRef<Path>>(path: P, id: u64) -> Result<Todo, Box<dyn std::error::Error>> {
    ensure_file_exists(&path)?;
    let mut todos = load_todos(&path)?;
    let mut found = None;
    for t in &mut todos {
        if t.id == id {
            t.done = !t.done;
            found = Some(t.clone());
            break;
        }
    }
    let found = found.ok_or_else(|| format!("todo with id {} not found", id))?;
    save_todos_atomic(path, &todos)?;
    Ok(found)
}

/// Remove a todo
#[allow(clippy::uninlined_format_args)]
pub fn remove_todo<P: AsRef<Path>>(path: P, id: u64) -> Result<Todo, Box<dyn std::error::Error>> {
    ensure_file_exists(&path)?;
    let mut todos = load_todos(&path)?;
    let pos = todos
        .iter()
        .position(|t| t.id == id)
        .ok_or_else(|| format!("todo with id {} not found", id))?;
    let removed = todos.remove(pos);
    save_todos_atomic(path, &todos)?;
    Ok(removed)
}
