use rocket::{Build, Rocket};
use rocket_db_pools::sqlx::{self, sqlite::SqliteQueryResult, Executor, SqlitePool};
use rocket_db_pools::{Connection, Database};

use super::schema::*;

#[derive(Database)]
#[database("wallpapers_db")]
pub struct WallpapersDb(SqlitePool);

pub async fn init_db(rocket: Rocket<Build>) -> Rocket<Build> {
    let db = WallpapersDb::fetch(&rocket)
        .expect("Failed to fetch GalleryDb");

    db
        .execute(INIT_DB)
        .await
        .expect("GalleryDb failed to initialize");

    rocket
}

pub async fn db_add_wallpaper(
    conn: &mut Connection<WallpapersDb>,
    wal: (String, String, String, String) // src, url, title (alt), tags
) -> Result<SqliteQueryResult, sqlx::Error> {
    println!("0");

    // Insert the wallpaper metadata
    sqlx::query(ADD_WALLPAPER_IF_NOT_EXISTS)
        .bind(&wal.0)
        .bind(&wal.1)
        .bind(&wal.2)
        .execute(&mut ***conn)
        .await?;
    println!("1");

    // Get the wallpaper's ID
    let wallpaper_id: i64 = sqlx::query_scalar(GET_WALLPAPER_ID)
        .bind(&wal.0)
        .bind(&wal.1)
        .fetch_one(&mut ***conn)
        .await?;
    println!("2");

    for tag in wal.3.split(',') {
        let tag = tag.trim();

        // Insert tag if not exists
        sqlx::query(ADD_TAG_IF_NOT_EXISTS)
            .bind(&tag)
            .execute(&mut ***conn)
            .await?;
        println!("3");

        // Get the tag's ID
        let tag_id: i64 = sqlx::query_scalar(GET_TAG_ID)
            .bind(&tag)
            .fetch_one(&mut ***conn)
            .await?;
        println!("4");

        // Link the wallpaper and the tag
        sqlx::query(LINK_WALLPAPER_TAG)
            .bind(&wallpaper_id)
            .bind(&tag_id)
            .execute(&mut ***conn)
            .await?;
        println!("5");
    }

    Ok(SqliteQueryResult::default())
}

pub async fn db_get_all_wallpapers(db: &mut Connection<WallpapersDb>) -> Result<Vec<(String, String, String)>, String> {
    Ok(
        sqlx::query_as(GET_ALL_WALLPAPERS)
            .fetch_all(&mut ***db)
            .await
            .map_err(|e| format!("Failed to query database: {}", e))?
    )
}
