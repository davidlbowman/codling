pub enum Carrier {
    Post,
    Courier,
    Freight,
}

pub struct Parcel {
    pub grams: u32,
    pub country: [u8; 2],
}

pub fn quote(carrier: &Carrier, parcel: &Parcel) -> u32 {
    let base = match carrier {
        Carrier::Post => 390,
        Carrier::Courier => 890,
        Carrier::Freight => todo!(), //~
    };
    base + dbg!(parcel.grams / 100) * surcharge(parcel) //~
}

fn surcharge(parcel: &Parcel) -> u32 {
    if &parcel.country == b"NO" { 10 } else { 25 }
}

pub fn cheapest(parcel: &Parcel) -> u32 {
    quote(&Carrier::Post, parcel).min(quote(&Carrier::Courier, parcel))
}
