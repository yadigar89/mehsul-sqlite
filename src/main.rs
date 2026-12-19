use clap::{Parser, Subcommand};
use rusqlite::Connection;

#[derive(Parser)]
struct Arqumentler{
    #[command(subcommand)]
    emr: Emr,
}
#[derive(Subcommand)]
enum Emr{
    Elave{
        #[arg(long)]
        ad: String,

        #[arg(long)]
        qiymet: f64,
    },
    Siyahi,
    Sil{
        #[arg(long)]
        ad: String,
    },
    Deyis{
        #[arg(long)]
        ad: String,

        #[arg(long)]
        qiymet: f64,
    },
}
fn setir_yaz(ad: &str, qiymet: f64) ->String {
    format!("{} - {} AZN", ad, qiymet)
}
fn main() {
    let arq = Arqumentler::parse();

    let baza = match Connection::open("mehsullar.db") {
        Ok(b) => b,
        Err(e) => {
            println!("Baza xetasi: {e}");
            return;
        }
    };
    if let Err(e) = baza.execute(
        "CREATE TABLE IF NOT EXISTS mehsullar (
                id INTEGER PRIMARY KEY,
                ad TEXT NOT NULL,
                qiymet REAL NOT NULL
        )",
        (),
    ) {
        println!("SQL xetasi: {e}");
        return;
    }
    match arq.emr {
        Emr::Elave { ad, qiymet } => {
            let netice = baza.execute(
                "INSERT INTO mehsullar (ad, qiymet) VALUES (?1, ?2)",
                (&ad, qiymet)
            );
            match netice {
                Ok(_) =>println!("Elave olundu: {} - {} AZN", ad, qiymet),
                Err(e) => println!("SQL xetasi: {e}"),
            }
        }
        Emr::Siyahi =>{
            let mut sorgu = match baza.prepare("SELECT ad, qiymet FROM mehsullar") {
                Ok(s) => s,
                Err(e) => {
                    println!("SQL xetasi: {e}");
                    return;
                }
            };
            let  neticeler = sorgu.query_map((), |setir| {
                let ad: String = setir.get(0)?;
                let qiymet: f64 = setir.get(1)?;
                Ok((ad, qiymet))
            });
            match neticeler {
                Ok(siralar) => {
                    for sira in siralar {
                        match sira {
                            Ok((ad, qiymet)) => println!("{}", setir_yaz(&ad, qiymet)),
                            Err(e) => println!("Setir xetasi: {e}"),
                        }
                    }
                }
                Err(e) => println!("SQL xetasi: {e}"),
            }
        }
        Emr::Sil { ad } => {
            let netice = baza.execute("DELETE FROM mehsullar WHERE ad = ?1", (&ad,));

            match netice{
                Ok(0) => println!("{} adli mehsul tapilmadi", ad),
                Ok(say) => println!("Silindi: {} setir", say),
                Err(e) => println!("SQL xetasi: {e}"),
            }
        }
        Emr::Deyis { ad, qiymet } => {
            let netice = baza.execute(
                "UPDATE mehsullar SET qiymet = ?1 WHERE ad = ?2 ",
                (qiymet, &ad),
            );
            match netice {
                Ok(0) => println!("{} adli mehsul tapilmadi", ad),
                Ok(_) => println!("Qiymet deyisdi: {} - {} AZN", ad, qiymet),
                Err(e) => println!("SQL xetasi: {e}"),
            }
        }
    }
}
#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn setir_duzgun_yazilir() {
        assert_eq!(setir_yaz("Alma", 1.5), "Alma - 1.5 AZN");
    }
}