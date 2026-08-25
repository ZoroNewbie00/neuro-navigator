use actix_web::{dev::Payload, FromRequest, HttpRequest};
use futures::future::{ready, Ready};
use jsonwebtoken::{decode, DecodingKey, Validation, Algorithm};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: String,
    exp: usize,
}

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: Uuid,
    pub clerk_id: String,
}

impl FromRequest for AuthUser {
    type Error = actix_web::Error;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        let token = req
            .headers()
            .get("Authorization")
            .and_then(|h| h.to_str().ok())
            .and_then(|s| s.strip_prefix("Bearer "));

        match token {
            None => ready(Err(actix_web::error::ErrorUnauthorized("missing token"))),
            Some(t) => {
                let secret = std::env::var("JWT_SECRET").unwrap_or_default();

                match decode::<Claims>(
                    t,
                    &DecodingKey::from_secret(secret.as_bytes()),
                    &Validation::new(Algorithm::HS256),
                ) {
                    Ok(data) => {
                        // sub is clerk_id, we derive a deterministic UUID from it
                        let user_id = Uuid::new_v5(
                            &Uuid::NAMESPACE_URL,
                            data.claims.sub.as_bytes(),
                        );
                        ready(Ok(AuthUser {
                            user_id,
                            clerk_id: data.claims.sub,
                        }))
                    }
                    Err(_) => ready(Err(actix_web::error::ErrorUnauthorized("invalid token"))),
                }
            }
        }
    }
}
