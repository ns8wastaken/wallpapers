pub const INIT_DB: &str = r#"
    CREATE TABLE IF NOT EXISTS wallpapers (
        id    INTEGER PRIMARY KEY AUTOINCREMENT,
        url   TEXT UNIQUE,
        src   TEXT UNIQUE,
        title TEXT
    );

    CREATE TABLE IF NOT EXISTS tags (
        id    INTEGER PRIMARY KEY AUTOINCREMENT,
        value TEXT UNIQUE
    );

    CREATE TABLE IF NOT EXISTS wallpaper_tags (
        wallpaper_id INTEGER,
        tag_id INTEGER,
        FOREIGN KEY (wallpaper_id) REFERENCES wallpapers(id),
        FOREIGN KEY (tag_id) REFERENCES tags(id),
        UNIQUE (wallpaper_id, tag_id)
    );
"#;

pub const ADD_WALLPAPER_IF_NOT_EXISTS: &str = r#"
    INSERT INTO wallpapers (url, src, title)
    VALUES ($1, $2, $3)
    ON CONFLICT(url) DO NOTHING;
"#;

pub const ADD_TAG_IF_NOT_EXISTS: &str = r#"
    INSERT INTO tags (value)
    VALUES ($1)
    ON CONFLICT(value) DO NOTHING;
"#;

pub const GET_TAG_ID: &str = r#"
    SELECT id FROM tags
    WHERE value = $1;
"#;

pub const GET_WALLPAPER_ID: &str = r#"
    SELECT id FROM wallpapers
    WHERE url = $1 OR src = $2;
"#;

pub const LINK_WALLPAPER_TAG: &str = r#"
    INSERT INTO wallpaper_tags (wallpaper_id, tag_id)
    VALUES ($1, $2)
    ON CONFLICT DO NOTHING;
"#;

pub const GET_ALL_WALLPAPERS: &str = r#"
    SELECT url, src, title FROM wallpapers;
"#;
