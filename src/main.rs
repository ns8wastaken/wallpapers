#[macro_use] extern crate rocket;

mod db;

use db::{db_add_wallpaper, db_get_all_wallpapers, init_db, WallpapersDb};
use rocket::fairing::AdHoc;
use rocket::form::{FromForm, Form};
use rocket::fs::FileServer;
use rocket_db_pools::{Connection, Database};
use rocket_dyn_templates::{context, Template};

#[derive(FromForm)]
struct WallpaperForm<'a> {
    pub url: &'a str,
    pub src: &'a str,
    pub alt: &'a str,
    pub tags: &'a str,
}

#[post("/api/upload", data = "<form>")]
async fn upload_wallpaper(
    form: Form<WallpaperForm<'_>>,
    mut conn: Connection<WallpapersDb>
) -> Template {
    let wallpaper = (
        String::from(form.url),
        String::from(form.src),
        String::from(form.alt),
        String::from(form.tags)
    );

    match db_add_wallpaper(&mut conn, wallpaper).await {
        Ok(_) => Template::render(
            "upload",
            context! { color: "#00ff00", message: "Successfully added the wallpaper!" }
        ),
        Err(e) => Template::render(
            "upload",
            context! { color: "#ff0000", message: format!("Failed to add wallpaper: {e}") }
        )
    }
}

#[get("/")]
async fn wallpapers(mut db: Connection<WallpapersDb>) -> Template {
    let wallpapers = db_get_all_wallpapers(&mut db)
        .await
        .expect("Failed to fetch wallpapers");

    Template::render("wallpapers", context! { wallpapers })
}

#[get("/upload")]
async fn upload() -> Template {
    Template::render("upload", context! { })
}

#[launch]
async fn rocket() -> _ {
    // Create data/wallpapers.sqlite
    std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .open("data/wallpapers.sqlite")
        .expect("Could not create the database at 'data/wallpapers.sqlite'");

    rocket::build()
        .attach(WallpapersDb::init())
        .attach(AdHoc::on_ignite("Init DB", init_db))
        .attach(Template::fairing())
        .mount("/static", FileServer::from("static/"))
        .mount("/", routes![
            wallpapers,
            upload_wallpaper,
            upload
        ])
}
