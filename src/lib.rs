use crate::{entries::POKÉDEX_ENTRIES, sprites::SPRITE_STRINGS};
use anyhow::{Result, anyhow};
use heck::ToTitleCase;
use inquire::{
    Autocomplete, CustomUserError, Text, autocompletion::Replacement, error::InquireResult,
    validator::Validation,
};
use owo_colors::{OwoColorize, Style};
use std::{fmt::Write, ops::Index, str::FromStr};
use strip_ansi_escapes::strip_str as strip_ansi;
use unicode_width::UnicodeWidthStr;

pub mod entries;
pub mod sprites;

// CONSTANTS & STATICS
// pub const THRESHOLD_DEFAULT: u8 = 128 + 32;
pub const POKÉMON_WORD_TITLECASE: &str = "Pokémon";
pub const POKÉMON_WORD_UPPERCASE: &str = "POKÉMON";

pub static POKÉMON_NAMES: [&str; 151] = [
    "bulbasaur",
    "ivysaur",
    "venusaur",
    "charmander",
    "charmeleon",
    "charizard",
    "squirtle",
    "wartortle",
    "blastoise",
    "caterpie",
    "metapod",
    "butterfree",
    "weedle",
    "kakuna",
    "beedrill",
    "pidgey",
    "pidgeotto",
    "pidgeot",
    "rattata",
    "raticate",
    "spearow",
    "fearow",
    "ekans",
    "arbok",
    "pikachu",
    "raichu",
    "sandshrew",
    "sandslash",
    "nidoran female",
    "nidorina",
    "nidoqueen",
    "nidoran male",
    "nidorino",
    "nidoking",
    "clefairy",
    "clefable",
    "vulpix",
    "ninetales",
    "jigglypuff",
    "wigglytuff",
    "zubat",
    "golbat",
    "oddish",
    "gloom",
    "vileplume",
    "paras",
    "parasect",
    "venonat",
    "venomoth",
    "diglett",
    "dugtrio",
    "meowth",
    "persian",
    "psyduck",
    "golduck",
    "mankey",
    "primeape",
    "growlithe",
    "arcanine",
    "poliwag",
    "poliwhirl",
    "poliwrath",
    "abra",
    "kadabra",
    "alakazam",
    "machop",
    "machoke",
    "machamp",
    "bellsprout",
    "weepinbell",
    "victreebel",
    "tentacool",
    "tentacruel",
    "geodude",
    "graveler",
    "golem",
    "ponyta",
    "rapidash",
    "slowpoke",
    "slowbro",
    "magnemite",
    "magneton",
    "farfetchd",
    "doduo",
    "dodrio",
    "seel",
    "dewgong",
    "grimer",
    "muk",
    "shellder",
    "cloyster",
    "gastly",
    "haunter",
    "gengar",
    "onix",
    "drowzee",
    "hypno",
    "krabby",
    "kingler",
    "voltorb",
    "electrode",
    "exeggcute",
    "exeggutor",
    "cubone",
    "marowak",
    "hitmonlee",
    "hitmonchan",
    "lickitung",
    "koffing",
    "weezing",
    "rhyhorn",
    "rhydon",
    "chansey",
    "tangela",
    "kangaskhan",
    "horsea",
    "seadra",
    "goldeen",
    "seaking",
    "staryu",
    "starmie",
    "mrmime",
    "scyther",
    "jynx",
    "electabuzz",
    "magmar",
    "pinsir",
    "tauros",
    "magikarp",
    "gyarados",
    "lapras",
    "ditto",
    "eevee",
    "vaporeon",
    "jolteon",
    "flareon",
    "porygon",
    "omanyte",
    "omastar",
    "kabuto",
    "kabutops",
    "aerodactyl",
    "snorlax",
    "articuno",
    "zapdos",
    "moltres",
    "dratini",
    "dragonair",
    "dragonite",
    "mewtwo",
    "mew",
];

/// Autocompletes Pokémon names
#[allow(unused)]
#[derive(Clone, Default)]
pub struct PokémonAutocomplete;

impl Autocomplete for PokémonAutocomplete {
    fn get_suggestions(&mut self, input: &str) -> Result<Vec<String>, CustomUserError> {
        let input = input.to_lowercase();
        Ok(POKÉMON_NAMES
            .iter()
            // .filter(|name| name.to_lowercase().starts_with(&input))
            .filter(|name| name.to_lowercase().contains(&input))
            .take(10)
            .map(|name| name.to_title_case())
            .collect())
    }

    fn get_completion(
        &mut self,
        input: &str,
        highlighted_suggestion: Option<String>,
    ) -> Result<Replacement, CustomUserError> {
        // Tab on a highlighted suggestion -> use it.
        if let Some(s) = highlighted_suggestion {
            return Ok(Replacement::Some(s));
        }
        // Otherwise, complete only if exactly one name matches.
        let matches = self.get_suggestions(input)?;
        Ok(match matches.as_slice() {
            [only] => Replacement::Some(only.clone()),
            _ => Replacement::None,
        })
    }
}

#[derive(Debug, Clone)]
pub enum PokédexEntryOrQuit {
    Quit,
    PokédexEntry(PokédexEntry),
}

/// Prompts the user for the name of a Pokémon.
///
/// If the user enters "quit" or "exit" then `Ok(PokédexEntryOrQuit::Quit)` is returned.
/// If the user enters the name of a Pokémon, that Pokémon's `PokédexEntry` is returned.
///
/// ## Errors
/// If an error occurs while getting user input with inquire (such as the user pressing Ctrl+c) then that `inquire::InquireError` is returned.
#[allow(unused)]
pub fn prompt_pokémon() -> InquireResult<PokédexEntryOrQuit> {
    let input = Text::new("Which Pokémon?")
        .with_help_message("Type 'quit' or 'exit' to quit the program")
        .with_autocomplete(PokémonAutocomplete)
        .with_validator(|input: &str| {
            // let is_name = POKÉMON_NAMES
            //     .iter()
            //     .any(|n| n.eq_ignore_ascii_case(input.trim()));

            if is_name_insensitive(input.trim())
                || input.eq_ignore_ascii_case("quit")
                || input.eq_ignore_ascii_case("exit")
            {
                Ok(Validation::Valid)
            } else {
                Ok(Validation::Invalid(
                    "That's not the name of a Pokémon name".into(),
                ))
            }
        })
        .prompt()?;

    if ["quit", "exit"].contains(&input.as_str()) {
        Ok(PokédexEntryOrQuit::Quit)
    } else {
        let name = input.to_lowercase();
        // Safety: This is safe because the validator checks the name.
        let pokédex_number =
            unsafe { PokédexNumber::try_from_name_insensitive(&name).unwrap_unchecked() };
        let pokédex_entry = POKÉDEX_ENTRIES[pokédex_number];
        Ok(PokédexEntryOrQuit::PokédexEntry(pokédex_entry))
    }
}

fn wrap_text(text: &str, max_width: usize) -> String {
    let mut lines = Vec::new();
    let mut current_line = String::new();
    let mut current_width = 0;

    for word in text.split_whitespace() {
        let word_width = word.chars().count();

        if current_width == 0 {
            // Start a new line with the word, even if the word itself exceeds max_width
            current_line.push_str(word);
            current_width = word_width;
        } else if current_width + 1 + word_width <= max_width {
            // Word fits on the current line with a preceding space
            current_line.push(' ');
            current_line.push_str(word);
            current_width += 1 + word_width;
        } else {
            // Push the completed line and start a new one
            lines.push(current_line);
            current_line = String::from(word);
            current_width = word_width;
        }
    }

    if !current_line.is_empty() {
        lines.push(current_line);
    }

    lines.join("\n")
}

/// Returns `true` if this is the name of a Pokémon (case SENSITIVE)
#[must_use]
pub fn is_name(name: &str) -> bool {
    PokédexNumber::try_from_name(name).is_some()
}

/// Returns `true` if this is the name of a Pokémon (case INSENSITIVE)
#[must_use]
pub fn is_name_insensitive(name: &str) -> bool {
    PokédexNumber::try_from_name_insensitive(name).is_some()
}

/// The visible width in characters. Ignores invisible characters and ANSII escape codes.
#[must_use]
pub fn visible_width(s: &str) -> usize {
    strip_ansi(s).width()
}

/// Prints two strings side by side.
/// ## Errors
/// If a `std::fmt::Error` occurs when writing to the resulting string, it is returned.
pub fn side_by_side_strings(
    left: &str,
    right: &str,
    gap: usize,
) -> Result<String, std::fmt::Error> {
    let left_lines: Vec<&str> = left.lines().collect();
    let right_lines: Vec<&str> = right.lines().collect();

    let width = left_lines
        .iter()
        .map(|l| visible_width(l))
        .max()
        .unwrap_or(0);
    let height = left_lines.len().max(right_lines.len());

    let mut out = String::new();
    for i in 0..height {
        let l = left_lines.get(i).copied().unwrap_or("");
        let r = right_lines.get(i).copied().unwrap_or("");
        let pad = width - visible_width(l) + gap;
        writeln!(&mut out, "{}{}{}", l, " ".repeat(pad), r)?;
    }
    Ok(out)
}

/// A Pokémon's number in the Pokédex.
/// Greater than 0 and less than 152.
#[derive(Debug, Clone, Copy)]
pub struct PokédexNumber {
    /// The Pokémon's number in the Pokédex.
    n: u8,
}

impl PokédexNumber {
    /// Returns a new `PokédexNumber` if `n` is greater than 0 and less than 152.
    #[must_use]
    pub const fn new(n: u8) -> Option<Self> {
        if n > 0 && n < 152 {
            Some(Self { n })
        } else {
            None
        }
    }

    /// The Pokémon's number in the Pokédex.
    #[must_use]
    pub const fn n(&self) -> u8 {
        self.n
    }

    /// Returns the position of a Pokémon in the Pokédex by name.
    #[must_use]
    #[allow(clippy::cast_possible_truncation)]
    pub fn try_from_name(name: &str) -> Option<Self> {
        let index = POKÉMON_NAMES.iter().position(|&x| x == name)?;
        Self::new(index as u8 + 1)
    }

    /// Returns the position of a Pokémon in the Pokédex by name.
    #[must_use]
    #[allow(clippy::cast_possible_truncation)]
    pub fn try_from_name_insensitive(name: &str) -> Option<Self> {
        let index = POKÉMON_NAMES
            .iter()
            .position(|&dex_name| dex_name.eq_ignore_ascii_case(name))?;
        Self::new(index as u8 + 1)
    }
}

impl From<PokédexNumber> for usize {
    fn from(value: PokédexNumber) -> Self {
        Self::from(value.n - 1)
    }
}

impl<T> Index<PokédexNumber> for [T; 151]
where
    Self: Index<usize, Output = T>,
{
    type Output = T;

    fn index(&self, index: PokédexNumber) -> &Self::Output {
        // A Pokedex number maps to an integer in the range 0..151 which is always a valid index for this array size.
        unsafe { self.get_unchecked(usize::from(index)) }
    }
}

impl std::fmt::Display for PokédexNumber {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:03}", self.n)
    }
}

/// Models a single Pokémon type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Type {
    Normal,
    Fighting,
    Flying,
    Poison,
    Ground,
    Rock,
    Bug,
    Ghost,
    Fire,
    Water,
    Grass,
    Electric,
    Psychic,
    Ice,
    Dragon,
}

impl Type {
    pub const VARIANTS: [Self; 15] = [
        Self::Normal,
        Self::Fighting,
        Self::Flying,
        Self::Poison,
        Self::Ground,
        Self::Rock,
        Self::Bug,
        Self::Ghost,
        Self::Fire,
        Self::Water,
        Self::Grass,
        Self::Electric,
        Self::Psychic,
        Self::Ice,
        Self::Dragon,
    ];

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Fighting => "Fighting",
            Self::Flying => "Flying",
            Self::Poison => "Poison",
            Self::Ground => "Ground",
            Self::Rock => "Rock",
            Self::Bug => "Bug",
            Self::Ghost => "Ghost",
            Self::Fire => "Fire",
            Self::Water => "Water",
            Self::Grass => "Grass",
            Self::Electric => "Electric",
            Self::Psychic => "Psychic",
            Self::Ice => "Ice",
            Self::Dragon => "Dragon",
        }
    }

    #[must_use]
    pub const fn as_color(self) -> (u8, u8, u8) {
        match self {
            Self::Normal => (64, 124, 128),
            Self::Fire => (230, 135, 40),
            Self::Water => (40, 160, 230),
            Self::Electric => (243, 220, 11),
            Self::Grass => (52, 199, 81),
            Self::Ice => (161, 220, 255),
            Self::Fighting => (179, 73, 28),
            Self::Poison => (141, 23, 171),
            Self::Ground => (144, 102, 39),
            Self::Flying => (27, 204, 239),
            Self::Psychic => (209, 93, 205),
            Self::Bug => (213, 172, 75),
            Self::Rock => (158, 140, 99),
            Self::Ghost => (20, 92, 118),
            Self::Dragon => (37, 28, 114),
        }
    }

    #[must_use]
    pub const fn as_style(self) -> Style {
        let (r, g, b) = self.as_color();
        Style::new().white().on_truecolor(r, g, b)
    }
}

impl std::fmt::Display for Type {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = self.as_str();
        write!(f, "{}", s.style(self.as_style()))
    }
}

/// How fast a Pokémon gains experience
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum GrowthRate {
    Fast,
    MediumFast,
    MediumSlow,
    Slow,
    Fluctuating,
}

impl FromStr for GrowthRate {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        match s {
            "growth_fast" => Ok(Self::Fast),
            "growth_medium_fast" => Ok(Self::MediumFast),
            "growth_medium_slow" => Ok(Self::MediumSlow),
            "growth_slow" => Ok(Self::Slow),
            "growth_fluctuating" => Ok(Self::Fluctuating),
            _ => Err(anyhow!("string doesn't match a growth rate")),
        }
    }
}

/// A Pokémon's entry in the Pokédex
#[derive(Debug, Clone, Copy)]
pub struct PokédexEntry {
    pub number: PokédexNumber,

    pub types: (Type, Option<Type>),

    pub category: &'static str,
    pub description: &'static str,
    pub evolutions: &'static str,
    pub tm_hm_moves: &'static str,
    pub level_one_moves: &'static str,

    pub height_feet: u8,
    pub height_inches: u8,
    pub weight_pounds: half::f16,
    pub hp: u8,
    pub attack: u8,
    pub defense: u8,
    pub speed: u8,
    pub special: u8,
    pub catch_rate: u8,
    pub base_exp: u8,

    pub growth_rate: GrowthRate,
}

impl PokédexEntry {
    /// The `PokédexEntry`'s name.
    #[must_use]
    pub fn name(&self) -> String {
        POKÉMON_NAMES[self.number].to_title_case()
    }

    /// Tries converting a name into a `PokédexEntry`.
    /// If the name is invalid, `None` is returned.
    #[must_use]
    pub fn try_from_name(name: &str) -> Option<Self> {
        let number = PokédexNumber::try_from_name(name)?;
        Some(POKÉDEX_ENTRIES[number])
    }

    /// Returns the static string of this Pokemon's sprite.
    #[must_use]
    pub fn string_sprite(&self) -> &'static str {
        SPRITE_STRINGS[self.number]
    }

    /// Returns the width of this `PokédexEntry`'s sprite in characters.
    /// Ansi escape codes are stripped
    #[allow(
        clippy::missing_panics_doc,
        reason = "sprites always have one or more lines"
    )]
    #[must_use]
    pub fn string_sprite_width(&self) -> usize {
        visible_width(self.string_sprite().lines().next().unwrap())
    }

    /// Prints this entry next to its sprite string.
    /// ## Errors
    /// If a `std::fmt::Error` occurs when writing to the resulting string, it is returned.
    pub fn show_beside_sprite(&self) -> Result<()> {
        println!(
            "{}",
            side_by_side_strings(self.string_sprite(), &self.to_string(), 2)?
        );
        Ok(())
    }

    #[must_use]
    fn format_long_string(&self, label: &str, text: &str) -> String {
        let terminal_width: usize = crossterm::terminal::size().unwrap().0.into();
        // let wrapping_point = terminal_width - self.sprite_width() - visible_width(label);
        let wrapping_point =
            terminal_width - (4 + self.string_sprite_width() + visible_width(label));

        // debugging text wrapping
        // fn bar(width: usize, r: u8, g: u8, b: u8) {
        //     print!("{}", "*".repeat(width).truecolor(r, g, b));
        // }

        // println!("sprite width, '{label}' width, text width");
        // bar(self.sprite_width(), 255, 255, 255);
        // bar(visible_width(label), 255, 255, 0);
        // bar(visible_width(text), 128, 128, 128);
        // println!();

        let wrapped_text: String = wrap_text(text, wrapping_point);

        let mut out: String = String::new();

        let mut lines = wrapped_text.lines();
        let Some(first_line) = lines.next() else {
            return out;
        };
        out.push_str(first_line);
        out.push('\n');

        for line in lines {
            // tab in lines after the first.
            let spaces = " ".repeat(visible_width(label) + 2);
            out.push_str(&(spaces + line));
            out.push('\n');
        }

        out.trim_suffix('\n').to_string()
    }

    fn write_number(
        &self,
        f: &mut std::fmt::Formatter<'_>,
        label_style: Style,
    ) -> std::fmt::Result {
        writeln!(f, "{}: {}", "NUMBER".style(label_style), self.number)
    }

    fn write_name(&self, f: &mut std::fmt::Formatter<'_>, label_style: Style) -> std::fmt::Result {
        writeln!(f, "{}: {}", "NAME".style(label_style), self.name())
    }

    fn write_category(
        &self,
        f: &mut std::fmt::Formatter<'_>,
        label_style: Style,
    ) -> std::fmt::Result {
        writeln!(f, "{}: {}", "CATEGORY".style(label_style), self.category)
    }

    fn write_description(
        &self,
        f: &mut std::fmt::Formatter<'_>,
        label_style: Style,
    ) -> std::fmt::Result {
        let label = "DESCRIPTION".style(label_style);

        writeln!(
            f,
            "{}: {}",
            label,
            self.format_long_string(&label.to_string(), self.description)
        )
    }

    fn write_type(&self, f: &mut std::fmt::Formatter<'_>, label_style: Style) -> std::fmt::Result {
        let (t1, maybe_t2) = self.types;
        if let Some(t2) = maybe_t2 {
            writeln!(f, "{}: {t1} {t2}", "TYPE".style(label_style))
        } else {
            writeln!(f, "{}: {t1}", "TYPE".style(label_style))
        }
    }

    fn write_height(
        &self,
        f: &mut std::fmt::Formatter<'_>,
        label_style: Style,
    ) -> std::fmt::Result {
        writeln!(
            f,
            "{}: {}' {}\"",
            "HEIGHT".style(label_style),
            self.height_feet,
            self.height_inches
        )
    }

    fn write_weight(
        &self,
        f: &mut std::fmt::Formatter<'_>,
        label_style: Style,
    ) -> std::fmt::Result {
        writeln!(
            f,
            "{}: {} lbs",
            "WEIGHT".style(label_style),
            self.weight_pounds
        )
    }

    fn write_hp(&self, f: &mut std::fmt::Formatter<'_>, label_style: Style) -> std::fmt::Result {
        writeln!(f, "{}: {}", "HP".style(label_style), self.hp)
    }

    fn write_attack(
        &self,
        f: &mut std::fmt::Formatter<'_>,
        label_style: Style,
    ) -> std::fmt::Result {
        writeln!(f, "{}: {}", "ATTACK".style(label_style), self.attack)
    }

    fn write_defense(
        &self,
        f: &mut std::fmt::Formatter<'_>,
        label_style: Style,
    ) -> std::fmt::Result {
        writeln!(f, "{}: {}", "DEFENSE".style(label_style), self.defense)
    }

    fn write_speed(&self, f: &mut std::fmt::Formatter<'_>, label_style: Style) -> std::fmt::Result {
        writeln!(f, "{}: {}", "SPEED".style(label_style), self.speed)
    }

    fn write_special(
        &self,
        f: &mut std::fmt::Formatter<'_>,
        label_style: Style,
    ) -> std::fmt::Result {
        writeln!(f, "{}: {}", "SPECIAL".style(label_style), self.special)
    }

    fn write_catch_rate(
        &self,
        f: &mut std::fmt::Formatter<'_>,
        label_style: Style,
    ) -> std::fmt::Result {
        writeln!(
            f,
            "{}: {}",
            "CATCH RATE".style(label_style),
            self.catch_rate
        )
    }

    fn write_base_exp(
        &self,
        f: &mut std::fmt::Formatter<'_>,
        label_style: Style,
    ) -> std::fmt::Result {
        writeln!(f, "{}: {}", "BASE EXP".style(label_style), self.base_exp)
    }

    fn write_tm_hm_moves(
        &self,
        f: &mut std::fmt::Formatter<'_>,
        label_style: Style,
    ) -> std::fmt::Result {
        let label = "TM/HM MOVES".style(label_style);

        writeln!(
            f,
            "{}: {}",
            label,
            self.format_long_string(&label.to_string(), self.tm_hm_moves)
        )
    }

    fn write_growth_rate(
        &self,
        f: &mut std::fmt::Formatter<'_>,
        label_style: Style,
    ) -> std::fmt::Result {
        writeln!(
            f,
            "{}: {:?}",
            "GROWTH RATE".style(label_style),
            self.growth_rate
        )
    }

    fn write_evolutions(
        &self,
        f: &mut std::fmt::Formatter<'_>,
        label_style: Style,
    ) -> std::fmt::Result {
        // format!("{}: {}", "EVOLUTIONS".style(label_style), self.evolutions);

        let label = "EVOLUTIONS".style(label_style);
        writeln!(
            f,
            "{label}: {}",
            self.format_long_string(&label.to_string(), self.evolutions)
        )
    }

    fn write_level_one_moves(
        &self,
        f: &mut std::fmt::Formatter<'_>,
        label_style: Style,
    ) -> std::fmt::Result {
        let label = "LEVEL 1 MOVES".style(label_style);
        writeln!(
            f,
            "{label}: {}",
            self.format_long_string(&label.to_string(), self.level_one_moves)
        )
    }
}

impl std::fmt::Display for PokédexEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let label_style = Style::new().yellow().on_black();
        self.write_name(f, label_style)?;
        self.write_number(f, label_style)?;
        self.write_category(f, label_style)?;
        self.write_description(f, label_style)?;
        self.write_type(f, label_style)?;
        self.write_evolutions(f, label_style)?;
        self.write_height(f, label_style)?;
        self.write_weight(f, label_style)?;
        self.write_hp(f, label_style)?;
        self.write_attack(f, label_style)?;
        self.write_defense(f, label_style)?;
        self.write_speed(f, label_style)?;
        self.write_special(f, label_style)?;
        self.write_catch_rate(f, label_style)?;
        self.write_base_exp(f, label_style)?;
        self.write_tm_hm_moves(f, label_style)?;
        self.write_level_one_moves(f, label_style)?;
        self.write_growth_rate(f, label_style)?;

        Ok(())
    }
}
