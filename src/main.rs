use martian::{date::darian::msd_to_darian, time::*};
use strum::Display;
use strum::FromRepr;

#[derive(Debug, Display, FromRepr)]
#[repr(u8)]
pub enum DarianMonth {
    Sagittarius = 1,
    Dhanus,
    Capricornus,
    Makara,
    Aquarius,
    Kumbha,
    Pisces,
    Mina,
    Aries,
    Mesha,
    Taurus,
    Rishabha,
    Gemini,
    Mithuna,
    Cancer,
    Karka,
    Leo,
    Simha,
    Virgo,
    Kanya,
    Libra,
    Tula,
    Scorpius,
    Vrishika,
}

#[derive(Debug, Display, FromRepr)]
#[repr(u8)]
pub enum DarianSol {
    Solis,
    Lunae,
    Martis,
    Mercurii,
    Jovis,
    Veneris,
    Saturni,
}

fn main() {
    let msd = msd_now().unwrap_or_default();
    let darian_date = msd_to_darian(msd).unwrap();

    let mtc = mtc_now().unwrap();

    let darian_month_name = DarianMonth::from_repr(darian_date.month).unwrap();
    let darian_sol_name = DarianSol::from_repr(darian_date.sol as u8).unwrap();

    println!(
        "{} {} {:02} {:02}:{:02}:{:02} MTC {}",
        darian_sol_name,
        darian_month_name,
        darian_date.sol as u8,
        mtc.hours,
        mtc.minutes,
        mtc.seconds,
        darian_date.year
    )
}
