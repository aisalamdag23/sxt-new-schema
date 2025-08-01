use w3io_partner_space_and_time::{
    SpaceAndTimeUser, SpaceAndTimeTable, TableAccessType, Error as SpaceAndTimeError,
};
use biscuit_auth::{KeyPair, PrivateKey};
use std::env;

type Result<T> = std::result::Result<T, SpaceAndTimeError>;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    println!("SxTDB New Schema");

    if let Err(e) = newtbl().await {
        println!("Error: {:?}", e);
    }
}

async fn newtbl() -> Result<()> {
    // auth---
    let user = SpaceAndTimeUser::load()?;
    let authenticated_user = user.authenticate().await?;
    let prikey = match env::var("PRIVATE_KEY") {
        Ok(val) => val,
        Err(e) => {
            println!("missing key: {:?}", e);
            return Ok(()); 
        }
    };
    let private_key = match PrivateKey::from_bytes_hex(&prikey) {
        Ok(pk) => pk,
        Err(e) => {
            println!("Invalid private key: {:?}", e);
             return Ok(()); // <-- Fix: return Ok(()) here
        }
    };
    let keypair = KeyPair::from(&private_key);
    // schema---
    let table = SpaceAndTimeTable::new(
        "testschema", // <-- Fix: use a valid schema name TODO
        "table_name", // <-- Fix: use a valid table name TODO
        Some(keypair),
        authenticated_user.clone(),
        TableAccessType::PublicRead,
    );
    // table---
    // replace with your actual table schema TODO
    let tbl_fields = "id VARCHAR(64) PRIMARY KEY, created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP";

    match table.create(tbl_fields.to_string()).await {
        Ok(_) => println!("Table created successfully"),
        Err(e) => println!("Table creation failed (may already exist): {:?}", e),
    }

    println!();
    Ok(())
}
