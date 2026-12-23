//! Plays songs to WAV files, for the studio and for the ear.
//!
//! `cargo run --release -p dc-music --example songs -- [--tape] [--check] [--levels] [--out folder] [ids]`
//!
//! Without ids it plays them all. `--tape` writes the mix before levelling, in
//! 32-bit float, which is what the studio lays the voices on. `--check` only reads.
//! `--levels` says how loud each track is on its own, as the ear weighs it.

use std::path::{Path, PathBuf};
use std::time::Instant;
use std::{error, fs, io, thread};

use dc_audio::SAMPLE_RATE;
use dc_music::{Song, catalog, level_db, master, play};

fn main() -> Result<(), Box<dyn error::Error>> {
    let mut folder =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../generated/music/beds");
    let (mut tape, mut check, mut levels) = (false, false, false);
    let mut ids = Vec::new();
    let mut words = std::env::args().skip(1);
    while let Some(word) = words.next() {
        match word.as_str() {
            "--tape" => tape = true,
            "--check" => check = true,
            "--levels" => levels = true,
            "--out" => folder = words.next().ok_or("--out needs a folder")?.into(),
            _ => ids.push(word),
        }
    }
    let songs: Vec<Song> = catalog()?
        .into_iter()
        .filter(|song| ids.is_empty() || ids.contains(&song.id))
        .collect();
    for song in &songs {
        println!(
            "{:<10} {:>5.1} s  {}, {}",
            song.id,
            song.length_s(),
            song.title,
            song.artist
        );
    }
    if check {
        return Ok(());
    }
    if levels {
        in_groups(&songs, |song| {
            let heard: Vec<String> = song
                .tracks()
                .map(|name| format!("{name} {:.1}", level_db(&play(&song.solo(name)))))
                .collect();
            println!("{:<10} {}", song.id, heard.join("  "));
            Ok(())
        })?;
        return Ok(());
    }
    fs::create_dir_all(&folder)?;
    let start = Instant::now();
    in_groups(&songs, |song| write(song, &folder, tape))?;
    println!(
        "{} songs in {:.1} s",
        songs.len(),
        start.elapsed().as_secs_f32()
    );
    Ok(())
}

/// Four songs at a time leave the rest of the computer usable.
fn in_groups(songs: &[Song], work: impl Fn(&Song) -> io::Result<()> + Sync) -> io::Result<()> {
    for group in songs.chunks(4) {
        thread::scope(|scope| -> io::Result<()> {
            let jobs: Vec<_> = group
                .iter()
                .map(|song| scope.spawn(|| work(song)))
                .collect();
            for job in jobs {
                job.join()
                    .map_err(|_| io::Error::other("a song panicked"))??;
            }
            Ok(())
        })?;
    }
    Ok(())
}

fn write(song: &Song, folder: &Path, raw: bool) -> io::Result<()> {
    let tape = play(song);
    let (bits, body): (u16, Vec<u8>) = if raw {
        let samples = tape.frames.iter().flatten();
        (
            32,
            samples.flat_map(|sample| sample.to_le_bytes()).collect(),
        )
    } else {
        let samples = master(&tape).samples;
        (
            16,
            samples
                .iter()
                .flat_map(|sample| sample.to_le_bytes())
                .collect(),
        )
    };
    let frame = bits / 8 * 2;
    let mut file = Vec::with_capacity(44 + body.len());
    file.extend(b"RIFF");
    file.extend((36 + body.len() as u32).to_le_bytes());
    file.extend(b"WAVEfmt \x10\0\0\0");
    file.extend((if raw { 3_u16 } else { 1 }).to_le_bytes());
    file.extend(2_u16.to_le_bytes());
    file.extend(SAMPLE_RATE.to_le_bytes());
    file.extend((SAMPLE_RATE * u32::from(frame)).to_le_bytes());
    file.extend(frame.to_le_bytes());
    file.extend(bits.to_le_bytes());
    file.extend(b"data");
    file.extend((body.len() as u32).to_le_bytes());
    file.extend(body);
    fs::write(folder.join(format!("{}.wav", song.id)), file)
}
