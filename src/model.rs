// use chrono::prelude::*;
use serde::{Deserialize, Serialize};
// use uuid::Uuid;
// use std::str::FromStr;
// use lazy_static::lazy::Lazy;

// // static test_id:Uuid = Uuid::new_v4();
// static test_id: Lazy<uuid::Uuid> = Lazy::new(|| {
//     let tmp = "9cb4cf49-5c3d-4647-83b0-8f3515da7be1";
//     let tmp = uuid::Uuid::from_str(tmp).unwrap();
//     tmp
// });

//static TYPE_ID: Uuid = Uuid::from_u128(0x9cb4cf49_5c3d_4647_83b0_8f3515da7be1);
// static TYPE_ID: String = "0x9cb4cf49_5c3d_4647_83b0_8f3515da7be1".to_string();

#[allow(non_snake_case)]
//#[derive(Debug, Deserialize, sqlx::FromRow, Serialize, Clone)]
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct User {
    pub user_id: String,
    pub name: String,
    // pub password: String,
    pub user_role: String,
    // pub photo: String,
    // pub verified: bool,
    // #[serde(rename = "createdAt")]
    // pub created_at: Option<DateTime<Utc>>,
    // #[serde(rename = "updatedAt")]
    // pub updated_at: Option<DateTime<Utc>>,
}

impl Default for User {
    fn default() -> Self {
        User { user_id: "0x9cb4cf49_5c3d_4647_83b0_8f3515da7be1".to_string(), user_role: "A".to_string(), name: "NOTSET".to_string() }
    }
}


#[derive(Debug, Deserialize)]
pub struct RegisterUserSchema {
    pub name: String,
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginUserSchema {
    pub USERNAME: String,
    pub PASSWORD: String,
}