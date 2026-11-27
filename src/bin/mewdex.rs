use anyhow::Result;
use clap::{Parser, builder::PossibleValuesParser};
use mewdex_lib::{ENTRIES, POKEMON_NAMES, name_to_number, prompt_pokemon_name};

/// Look up a first-generation Pokémon.
#[derive(clap::Parser)]
#[command(name = "MewDex")]
#[command(about)]
#[command(version, after_help = "Examples:\n  mewdex pikachu\n  mewdex MEWTWO")]
struct Cli {
    /// Name of the Pokémon (case-insensitive)
    #[arg(
        value_parser = PossibleValuesParser::new(POKEMON_NAMES),
        ignore_case = true,
        hide_possible_values = true,
    )]
    name: Option<String>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let name = match cli.name {
        Some(name) => name.to_lowercase(),
        None => prompt_pokemon_name()?,
    };

    // for name in POKEMON_NAMES {
    //     let entry = &ENTRIES[name_to_number(name).unwrap()];
    //     entry.show_beside_sprite()?;
    // }

    let entry = &ENTRIES[name_to_number(&name).unwrap()];
    entry.show_beside_sprite()?;

    Ok(())
}
