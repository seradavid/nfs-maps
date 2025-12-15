use std::fs;

use bincode::{Decode, Encode};

pub trait SerializableData: Encode + for<'de> Decode<()> {}

impl<T> SerializableData for T where T: Encode + for<'de> Decode<()> {}

pub fn load_cache<T: SerializableData>(filename: &str) -> Result<T, Box<dyn std::error::Error>> {
    let mut file = fs::File::open(filename)?;
    let (cached_data, _): (T, usize) =
        bincode::decode_from_std_read(&mut file, bincode::config::standard()).unwrap();
    Ok(cached_data)
}

pub fn save_cache<T: SerializableData>(
    filename: &str,
    data: &T,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut file = fs::File::create(filename)?;
    bincode::encode_into_std_write(&data, &mut file, bincode::config::standard())?;
    Ok(())
}
