#[macro_use]
extern crate rocket;
use rocket::serde::{Serialize, json::Json};
use rusqlite::Connection;
use xdg::BaseDirectories;

#[derive(Serialize)]
#[serde(crate = "rocket::serde")]
pub struct BookmarkResult {
    pub title: String,
    pub storage_uri: String,
}

#[get("/<note_id>")]
fn index(note_id: &str) -> Option<Json<Vec<BookmarkResult>>> {
    let xdg_dirs = BaseDirectories::with_prefix("bookrust");
    let db_path = xdg_dirs.place_data_file("data.db").ok()?;
    let conn = Connection::open(db_path).ok()?;

    let mut stmt = conn
        .prepare(
            "SELECT b.title, b.storage_uri 
         FROM bookmarks b
         JOIN bookmark_note_relation r ON b.id = r.bookmark_id
         WHERE r.note_id = ?1",
        )
        .ok()?;

    let bookmarks: Vec<BookmarkResult> = stmt
        .query_map([note_id], |row| {
            Ok(BookmarkResult {
                title: row.get(0)?,
                storage_uri: row.get(1)?,
            })
        })
        .ok()?
        .filter_map(Result::ok)
        .collect();

    Some(Json(bookmarks))
}

#[launch]
fn rocket() -> _ {
    rocket::build().mount("/", routes![index])
}
