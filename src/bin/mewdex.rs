use anyhow::Result;
use clap::{Parser, builder::PossibleValuesParser};
use mewdex_lib::{
    POKÉMON_NAMES, PokédexEntry, PokédexEntryOrQuit, entries::POKÉDEX_ENTRIES, prompt_pokémon,
};

/// Look up a Pokémon by command line argument.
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

#[allow(unused)]
fn show_all_entries() -> Result<()> {
    POKÉDEX_ENTRIES
        .iter()
        .try_for_each(PokédexEntry::show_beside_sprite)
}

#[allow(clippy::unwrap_used, clippy::expect_used)]
fn main() -> Result<()> {
    let cli = Cli::parse();
    // Name passed by command line argument.
    // Just parse it and return immediately.
    if let Some(name) = cli.name.map(|x| x.to_lowercase()) {
        // Shouldn't panic since we check that the name is valid when we call `Cli::parse()`.
        let entry = PokédexEntry::try_from_name(&name).unwrap();
        entry.show_beside_sprite()?;
        return Ok(());
    }

    // Looping prompt where entering "quit" or "exit" quits.
    loop {
        match prompt_pokémon()? {
            PokédexEntryOrQuit::Quit => break,
            PokédexEntryOrQuit::PokédexEntry(pokédex_entry) => {
                pokédex_entry.show_beside_sprite()?;
            }
        }
    }
    Ok(())
}
