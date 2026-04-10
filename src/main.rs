mod cover;
mod embed;

use anyhow::{Context, Result};
use clap::Parser;
use colored::*;
use cover::{find_cover, select_cover};
use embed::{embed_cover, has_cover, supported_audio_format};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Parser)]
#[command(
    name = "embedcover",
    version = "1.0.0",
    about = "Embed cover art into audio files",
    long_about = None
)]
struct Args {
    #[arg(default_value = ".")]
    path: PathBuf,

    #[arg(short, long)]
    force: bool,

    #[arg(short, long)]
    auto: bool,

    #[arg(long)]
    dry_run: bool,
}

#[derive(Debug, Default)]
struct Stats {
    processed: usize,
    skipped_existing: usize,
    skipped_no_cover: usize,
    errors: usize,
}

fn main() -> Result<()> {
    let args = Args::parse();

    let target_dir = if args.path == PathBuf::from(".") {
        std::env::current_dir().context("Failed to get current directory")?
    } else {
        args.path
            .canonicalize()
            .with_context(|| format!("Invalid path: {}", args.path.display()))?
    };

    if !target_dir.is_dir() {
        anyhow::bail!("Path is not a directory: {}", target_dir.display());
    }

    println!("{}", "═".repeat(50).bright_black());
    println!("  {}", "embedcover".bright_cyan().bold());
    println!(
        "  Directory: {}",
        target_dir.display().to_string().bright_white()
    );
    println!("{}", "═".repeat(50).bright_black());

    let mut stats = Stats::default();

    process_directory(&target_dir, &args, &mut stats)?;

    print_summary(&stats);

    Ok(())
}

fn process_directory(dir: &Path, args: &Args, stats: &mut Stats) -> Result<()> {
    let cover_candidates = find_cover(dir)?;

    let Some(candidates) = cover_candidates else {
        println!(
            "{}",
            format!("  ⚠ No cover found in: {}", dir.display()).yellow()
        );
        return Ok(());
    };

    // Select cover (interactive or auto)
    let selected_cover = match select_cover(candidates, args.auto) {
        Ok(c) => c,
        Err(e) => {
            println!("{}", format!("  ✗ Error selecting cover: {}", e).red());
            stats.errors += 1;
            return Ok(());
        }
    };

    println!(
        "  → Using: {} ({}x{})",
        selected_cover
            .path
            .file_name()
            .unwrap()
            .to_str()
            .unwrap()
            .bright_cyan(),
        selected_cover.dimensions.0,
        selected_cover.dimensions.1
    );

    // Search for audio files
    let audio_files: Vec<_> = WalkDir::new(dir)
        .max_depth(1) // Top level only, no subdirectories
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .filter(|e| supported_audio_format(e.path()))
        .map(|e| e.path().to_path_buf())
        .collect();

    if audio_files.is_empty() {
        println!("{}", "  ⚠ No audio files found".yellow());
        return Ok(());
    }

    for audio_path in audio_files {
        process_audio_file(&audio_path, &selected_cover.path, args, stats)?;
    }

    Ok(())
}

fn process_audio_file(
    audio_path: &Path,
    cover_path: &Path,
    args: &Args,
    stats: &mut Stats,
) -> Result<()> {
    let file_name = audio_path.file_name().unwrap().to_str().unwrap();

    // Check if already has cover
    let has_existing = match has_cover(audio_path) {
        Ok(v) => v,
        Err(e) => {
            println!(
                "  {} {} ({})",
                "✗".red(),
                file_name,
                e.to_string().bright_black()
            );
            stats.errors += 1;
            return Ok(());
        }
    };

    if has_existing && !args.force {
        println!(
            "  {} {} {}",
            "⊘".bright_black(),
            file_name.bright_black(),
            "[already has cover]".bright_black()
        );
        stats.skipped_existing += 1;
        return Ok(());
    }

    if args.dry_run {
        let action = if has_existing {
            "would replace"
        } else {
            "would embed"
        };
        println!(
            "  {} {} {} {}",
            "[DRY-RUN]".cyan(),
            action.cyan(),
            cover_path.file_name().unwrap().to_str().unwrap().cyan(),
            format!("in {}", file_name).cyan()
        );
        if has_existing {
            stats.skipped_existing += 1;
        } else {
            stats.processed += 1;
        }
        return Ok(());
    }

    // Execute embedding
    match embed_cover(audio_path, cover_path) {
        Ok(_) => {
            let action = if has_existing { "Replaced" } else { "Embedded" };
            println!(
                "  {} {} {}",
                "✓".green(),
                file_name,
                format!("→ {} cover", action).bright_black()
            );
            stats.processed += 1;
        }
        Err(e) => {
            println!(
                "  {} {} ({})",
                "✗".red(),
                file_name,
                e.to_string().bright_black()
            );
            stats.errors += 1;
        }
    }

    Ok(())
}

fn print_summary(stats: &Stats) {
    println!("{}", "─".repeat(50).bright_black());
    println!("{}", "Summary:".bold());
    println!(
        "  {} Processed: {}",
        "•".green(),
        format!("{}", stats.processed).green().bold()
    );

    if stats.skipped_existing > 0 {
        println!(
            "  {} Skipped (already had): {}",
            "•".bright_black(),
            format!("{}", stats.skipped_existing).bright_black()
        );
    }

    if stats.skipped_no_cover > 0 {
        println!(
            "  {} Skipped (no cover): {}",
            "•".yellow(),
            format!("{}", stats.skipped_no_cover).yellow()
        );
    }

    if stats.errors > 0 {
        println!(
            "  {} Errors: {}",
            "•".red(),
            format!("{}", stats.errors).red().bold()
        );
    }
    println!("{}", "═".repeat(50).bright_black());
}
