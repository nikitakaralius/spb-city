//! translate <папка>: переводит пары шейдеров, снятые из игры, и называет те, что не поддались.

use std::{env, fs, process::ExitCode, time::Instant};
use translate::{Integers, Shared, translate};

fn main() -> ExitCode {
    let folder = env::args().nth(1).expect("translate <папка>");
    let shared = Shared::new([]);
    let (mut count, mut failed) = (0, 0);
    let started = Instant::now();
    for entry in fs::read_dir(&folder).expect("нет папки").flatten() {
        let Ok(pair) = serde_json::from_str::<serde_json::Value>(&fs::read_to_string(entry.path()).unwrap()) else { continue };
        let (Some(vertex), Some(fragment)) = (pair["vertex"].as_str(), pair["fragment"].as_str()) else { continue };
        count += 1;
        if let Err(error) = translate(vertex, fragment, &shared, &Integers::new()) {
            failed += 1;
            println!(
                "{}\n{}\n",
                entry.file_name().display(),
                error.lines().take(9).map(|line| line.chars().take(200).collect::<String>()).collect::<Vec<_>>().join("\n")
            );
        }
    }
    println!("переведено {} из {count} за {} мс", count - failed, started.elapsed().as_millis());
    if failed == 0 { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}
