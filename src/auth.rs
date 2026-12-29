use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier, password_hash::Error};

pub fn hashed_password(password: &str) -> Result<String, Error>{
    let agon = Argon2::default();
    
    let hashed = agon
        .hash_password(password.as_bytes())
        .map(|hash| hash.to_string());

    return hashed;
}

pub fn verify_password(password: &str, stored_hash: &str) -> Result<bool, Error> {
   let hash_store = PasswordHash::new(stored_hash)?;

   let argon = Argon2::default()
       .verify_password(password.as_bytes(), &hash_store);

   match argon {
       Ok(_) => {
           Ok(true)
       }
       Err(Error::PasswordInvalid) => {
           Ok(false)
       }
       Err(err) => {
           Err(err)
       }
   }
}

#[cfg(test)]
mod tests {
    use crate::get_walkers;

    use super::*;

    #[test]
    fn hash_and_verify_password_test() {
        let password = "csjdcnsjdcnincjcmsksmcmnji_dfj34ry3f";

        // 1. Test password hashing
        let hash = hashed_password(password).expect("Failed to hash password");
        assert_ne!(hash, password);
        assert!(hash.starts_with("$argon2id$"));

        // 2. Confirm random salting produces a different hash each time
        let second_hash = hashed_password(password).expect("Failed to hash password");
        assert_ne!(hash, second_hash);

        // 3. Verify the correct password returns Ok(true)
        let is_valid = verify_password(password, &hash).expect("Verification errored");
        assert!(is_valid);

        // 4. Verify an incorrect password returns Ok(false)
        let is_invalid = verify_password("wrong_password", &hash).expect("Verification errored");
        assert!(!is_invalid);
    }

    #[test]
    fn verify_malformed_hash_returns_err() {
        let result = verify_password("any_password", "not_a_valid_phc_hash");
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_get_walkers() {
        dotenvy::dotenv().ok();
    
        let database_url = std::env::var("DATABASE_URL").unwrap();
    
        let pool = sqlx::PgPool::connect(&database_url)
            .await
            .unwrap();
    
        let walkers = get_walkers(&pool).await.unwrap();
    
        assert_eq!(walkers.len(), 3);
        assert_eq!(walkers[0].name, "John Smith");
        assert_eq!(walkers[1].name, "David Brown");
        assert_eq!(walkers[2].name, "Michael James");
    }
}
