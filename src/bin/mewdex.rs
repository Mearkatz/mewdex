use anyhow::Result;
use clap::{Parser, builder::PossibleValuesParser};
use mewdex_lib::{
    POKÉDEX_ENTRIES, POKÉMON_NAMES, PokédexEntryOrQuit, Type, name_to_number, prompt_pokemon,
};

/// Look up a first-generation Pokémon.
#[derive(clap::Parser)]
#[command(name = "MewDex")]
#[command(about)]
#[command(version, after_help = "Examples:\n  mewdex pikachu\n  mewdex MEWTWO")]
struct Cli {
    /// Name of the Pokémon (case-insensitive)
    #[arg(
        value_parser = PossibleValuesParser::new(POKÉMON_NAMES),
        ignore_case = true,
        hide_possible_values = true,
    )]
    name: Option<String>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    // Name passed by command line argument.
    // Just parse it and return immediately.
    if let Some(name) = cli.name.map(|x| x.to_lowercase()) {
        let entry = &POKÉDEX_ENTRIES[name_to_number(&name).unwrap()];
        entry.show_beside_sprite()?;
        return Ok(());
    }

    // Looping prompt where entering "quit" or "exit" quits.
    loop {
        match prompt_pokemon()? {
            PokédexEntryOrQuit::Quit => break,
            PokédexEntryOrQuit::PokédexEntry(pokédex_entry) => {
                pokédex_entry.show_beside_sprite()?;
            }
        }
    }
    Ok(())
}
