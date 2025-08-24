use serde::{Deserialize, Serialize};
use uuid::Uuid;
use sqlx::Type;
use chrono::NaiveDateTime;
use std::str::FromStr;
use std::fmt;

#[derive(Serialize, Deserialize, Debug, Type, PartialEq, Eq)]
#[sqlx(type_name = "tea_genre", rename_all = "PascalCase")]
pub enum TeaGenre {
    White,
    Green,
    Oolong,
    Black,
    #[serde(rename = "Pu-erh")]
    #[sqlx(rename = "Pu-erh")]
    PuErh,
    Yellow,
    Fermented,
}

impl fmt::Display for TeaGenre {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            match self {
                TeaGenre::White => "White",
                TeaGenre::Green => "Green",
                TeaGenre::Oolong => "Oolong",
                TeaGenre::Black => "Black",
                TeaGenre::PuErh => "Pu-erh",
                TeaGenre::Yellow => "Yellow",
                TeaGenre::Fermented => "Fermented",
            }
        )
    }
}

impl FromStr for TeaGenre {
    type Err = ();

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        match input {
            "White" => Ok(TeaGenre::White),
            "Green" => Ok(TeaGenre::Green),
            "Oolong" => Ok(TeaGenre::Oolong),
            "Black" => Ok(TeaGenre::Black),
            "Pu-erh" => Ok(TeaGenre::PuErh),
            "Yellow" => Ok(TeaGenre::Yellow),
            "Fermented" => Ok(TeaGenre::Fermented),
            _ => Err(()),
        }
    }
}


#[derive(Serialize, Deserialize, Debug, Type)]
#[sqlx(type_name = "tea_season", rename_all = "PascalCase")]
pub enum TeaSeason {
    Spring,
    Summer,
    Fall,
    Winter,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct NewTea {
    pub name: String,
    pub genre: TeaGenre,
    pub year: Option<i32>,
    pub season: Option<TeaSeason>,
    pub steeps: Option<i32>,
    pub rating_hot: Option<i32>,
    pub rating_iced: Option<i32>,
    pub rating_coldbrew: Option<i32>,
    // Photos omitted here; handled by upload microservice later
}

#[derive(Serialize, Deserialize, Debug, sqlx::FromRow)]
pub struct Tea {
    pub id: Uuid,
    pub name: String,
    pub genre: TeaGenre,
    pub year: Option<i32>,
    pub season: Option<TeaSeason>,
    pub steeps: Option<i32>,
    pub rating_hot: Option<i32>,
    pub rating_iced: Option<i32>,
    pub rating_coldbrew: Option<i32>,
    pub created_at: chrono::NaiveDateTime,
    pub dry_photo: Option<Vec<u8>>,
    pub wet_photo: Option<Vec<u8>>,
}
