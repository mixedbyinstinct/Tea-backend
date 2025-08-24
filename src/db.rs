use crate::models::{NewTea, Tea, TeaGenre};
use sqlx::{PgPool, query_as};
use uuid::Uuid;

pub async fn insert_tea(pool: &PgPool, new_tea: NewTea) -> Result<Uuid, sqlx::Error> {
    let rec = sqlx::query_scalar(
        r#"
        INSERT INTO teas (name, genre, year, season, steeps, rating_hot, rating_iced, rating_coldbrew)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        RETURNING id
        "#
    )
    .bind(new_tea.name)
    .bind(new_tea.genre)
    .bind(new_tea.year)
    .bind(new_tea.season)
    .bind(new_tea.steeps)
    .bind(new_tea.rating_hot)
    .bind(new_tea.rating_iced)
    .bind(new_tea.rating_coldbrew)
    .fetch_one(pool)
    .await?;
    Ok(rec)
}

pub async fn get_teas_by_genre(pool: &PgPool, genre: TeaGenre) -> Result<Vec<Tea>, sqlx::Error> {
    let rows = query_as::<_, Tea>(
        r#"
        SELECT id, name, genre, year, season,
               steeps, rating_hot, rating_iced, rating_coldbrew, created_at, dry_photo, wet_photo
        FROM teas
        WHERE genre = $1
        ORDER BY created_at DESC
        "#
    )
    .bind(genre)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}


pub async fn update_photo(
    pool: &PgPool,
    id: Uuid,
    dry: Option<Vec<u8>>,
    wet: Option<Vec<u8>>,
) -> Result<(), sqlx::Error> {
    if let Some(dry) = dry {
        sqlx::query(
            "UPDATE teas SET dry_photo = $1 WHERE id = $2"
        )
        .bind(dry)
        .bind(id)
        .execute(pool)
        .await?;
    }

    if let Some(wet) = wet {
        sqlx::query(
            "UPDATE teas SET wet_photo = $1 WHERE id = $2"
        )
        .bind(wet)
        .bind(id)
        .execute(pool)
        .await?;
    }

    Ok(())
}

pub async fn get_tea_by_id(pool: &PgPool, id: Uuid) -> Result<Tea, sqlx::Error> {
    query_as::<_, Tea>(
        r#"
        SELECT id, name, genre, year, season,
               steeps, rating_hot, rating_iced, rating_coldbrew,
               created_at, dry_photo, wet_photo
        FROM teas
        WHERE id = $1
        "#
    )
    .bind(id)
    .fetch_one(pool)
    .await
}

