extern crate chrono;
use std::io;

use chrono::{Duration, NaiveDate};

const GARANTI: u32 = 365 * 2;
const REKLAMASJON: u32 = 365 * 5;

fn diff_dato(kjopsdato: NaiveDate, rapportdato: NaiveDate) -> i64 {
    let varighet: Duration = rapportdato.signed_duration_since(kjopsdato);
    varighet.num_days()
}

fn sjekk_garanti_reklamasjon(diff_dager: i64) -> String {
    if diff_dager <= GARANTI as i64 {
        String::from("Produktet er innenfor garantitiden på 2 år.")
    } else if diff_dager <= REKLAMASJON as i64 {
        String::from("Garantitiden er utgått, men er innenfor reklamasjonstiden på 5 år. ")
    } else {
        String::from("Både garanti og reklamasjonstiden er utgått")
    }
}

fn hent_dato(melding: &str) -> NaiveDate {
    loop {
        println!("{melding}");

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Feil dato format, bruk DD.MM.YYYY");
        let input = input.trim();

        match NaiveDate::parse_from_str(input, "%d.%m.%Y") {
            Ok(date) => return date,
            Err(_) => {
                println!("Ugyldig dato format. Vennligst bruk DD.MM.YYYY")
            }
        }
    }
}

fn main() {
    let kjopsdato = hent_dato("Skriv inn kjøpsdato (DD.MM.YYYY):");
    let rapportdato = hent_dato("Skriv inn rapportdato (DD.MM.YYYY):");

    let diff_dager = diff_dato(kjopsdato, rapportdato);
    let status = sjekk_garanti_reklamasjon(diff_dager);

    println!("Antall dager mellom kjøpsdato og rapporter dato er: {diff_dager}");
    println!("{status}");
}
