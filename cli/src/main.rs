use clap::Parser;
use crypto_primitives::{perform_a_kdf, generate_sacred_salt, generate_ecc_keypair};
use hex::encode;

#[derive(Parser, Debug)]
#[command(version, about = "Veritas Sigillāre CLI")]
struct Args {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, clap::Subcommand)]
enum Commands {
    RitualKey {
        #[arg(long)]
        entropy_phrase: String,
        #[arg(long, value_parser = clap::value_parser!(u8).range(1..=12))]
        zodiac_factor: u8,
    },
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    match args.command {
        Commands::RitualKey { entropy_phrase, zodiac_factor } => {
            println!("--- Ritual A-KDF (zodiac {}) ---", zodiac_factor);
            let core_key_bytes = entropy_phrase.as_bytes();
            let sacred_salt = generate_sacred_salt(zodiac_factor);
            println!("Sacred Salt: {}", encode(sacred_salt));
            let final_key = perform_a_kdf(core_key_bytes, zodiac_factor);
            println!("Private Sigil (K_Sigil): {}", encode(final_key));
            let (secret, verifying_key) = generate_ecc_keypair(final_key)?;
            println!("ECC Secret (raw): {}", encode(secret.to_bytes()));
            println!("Public Sigil (compressed): {}", encode(verifying_key.to_sec1_bytes()));
        }
    }

    Ok(())
}
