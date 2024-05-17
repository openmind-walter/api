use base64::{engine::general_purpose, Engine as _};
use chrono;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

// use crate::jwt_auth::UserFields;

#[derive(Debug, Serialize, Deserialize)]
pub struct TokenDetails {
    pub user_fields: Value,
    pub token: Option<String>,
    pub token_uuid: uuid::Uuid,
    pub expires_in: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TokenClaims {
    pub user_fields: Value,
    pub token_uuid: uuid::Uuid,
    pub exp: i64,
    pub iat: i64,
    // pub nbf: i64,
}


// pub fn generate_token(
//     user_fields: Value,
//     max_age: i64,
//     private_key: String,
// ) -> Result<TokenDetails, (StatusCode, Json<serde_json::Value>)> {
//     token::generate_jwt_token(user_fields, max_age, private_key).map_err(|e| {
//         let error_response = serde_json::json!({
//             "status": "error",
//             "message": format!("error generating token: {}", e),
//         });
//         tracing::error!(">> 500 generate token {:?}", &error_response);
//         (StatusCode::INTERNAL_SERVER_ERROR, Json(error_response))
//     })
// }

pub fn generate_jwt_token(
    user_fields: Value,
    ttl: i64,
    private_key: String,
) -> Result<TokenDetails, jsonwebtoken::errors::Error> {
    let bytes_private_key = general_purpose::STANDARD.decode(private_key).unwrap();
    let decoded_private_key = String::from_utf8(bytes_private_key).unwrap();

    let now = chrono::Utc::now();
    let mut token_details = TokenDetails {
        token: None,
        token_uuid: Uuid::new_v4(),
        user_fields: user_fields,
        // user_fields: user_fields.clone(),
        expires_in: Some((now + chrono::Duration::minutes(ttl)).timestamp()),
        // token: None,
    };

    let claims = TokenClaims {
        token_uuid: token_details.token_uuid,
        user_fields: token_details.user_fields.clone(),
        exp: token_details.expires_in.unwrap(),
        iat: now.timestamp(),
        // nbf: now.timestamp(),
    };

    let header = jsonwebtoken::Header::new(jsonwebtoken::Algorithm::RS256);
    let token = jsonwebtoken::encode(
        &header,
        &claims,
        &jsonwebtoken::EncodingKey::from_rsa_pem(decoded_private_key.as_bytes())?,
    )?;
    token_details.token = Some(token);
    Ok(token_details)
}

pub fn verify_jwt_token(
    public_key: String,
    token: &str,
) -> Result<TokenDetails, jsonwebtoken::errors::Error> {
    let bytes_public_key = general_purpose::STANDARD.decode(public_key).unwrap();
    let decoded_public_key = String::from_utf8(bytes_public_key).unwrap();

    let validation = jsonwebtoken::Validation::new(jsonwebtoken::Algorithm::RS256);

    let decoded = jsonwebtoken::decode::<TokenClaims>(
        token,
        &jsonwebtoken::DecodingKey::from_rsa_pem(decoded_public_key.as_bytes())?,
        &validation,
    )?;

    // let token_uuid = Uuid::parse_str(decoded.claims.token_uuid.as_str()).unwrap();
    let token_uuid = decoded.claims.token_uuid;

    let user_fields = decoded.claims.user_fields;
    tracing::info!("JWT Validate {:?}", user_fields);
    Ok(TokenDetails {
        token: None,
        user_fields,
        token_uuid,
        expires_in: None,
    })
}



pub fn extract_token(
    public_key: String,
    token: &str,
) -> Result<TokenDetails, Box<dyn std::error::Error>> {
        // ) -> Result<TokenDetails, jsonwebtoken::errors::Error> {
    let bytes_public_key = general_purpose::STANDARD.decode(public_key)?;
    let decoded_public_key = String::from_utf8(bytes_public_key)?;

    let mut validation = jsonwebtoken::Validation::new(jsonwebtoken::Algorithm::RS256);
    validation.validate_exp = false; // Ignore token expiration

    let decoded = jsonwebtoken::decode::<TokenClaims>(
        token,
        &jsonwebtoken::DecodingKey::from_rsa_pem(decoded_public_key.as_bytes())?,
        &validation,
    )?;

    // let token_uuid = Uuid::parse_str(decoded.claims.token_uuid.as_str()).unwrap();
    let token_uuid = decoded.claims.token_uuid;
    let user_fields = decoded.claims.user_fields;
    tracing::info!("JWT Validate {:?}", user_fields);
    Ok(TokenDetails {
        token: None,
        user_fields,
        token_uuid,
        expires_in: None,
    })
}
