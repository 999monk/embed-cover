use anyhow::{bail, Context, Result};
use image::ImageReader;
use std::path::{Path, PathBuf};

const PRIORITY_NAMES: &[&str] = &["cover", "folder", "front", "albumart"];
const EXTENSIONS: &[&str] = &["jpg", "jpeg", "png"];

#[derive(Debug, Clone)]
pub struct CoverCandidate {
    pub path: PathBuf,
    pub dimensions: (u32, u32),
    pub area: u32,
}

impl CoverCandidate {
    fn new(path: PathBuf) -> Result<Self> {
        let reader = ImageReader::open(&path)
            .with_context(|| format!("Failed to open image: {}", path.display()))?;

        let dimensions = reader
            .into_dimensions()
            .with_context(|| format!("Failed to read dimensions: {}", path.display()))?;

        let area = dimensions.0 * dimensions.1;

        Ok(CoverCandidate {
            path,
            dimensions,
            area,
        })
    }
}

pub fn find_cover(dir: &Path) -> Result<Option<Vec<CoverCandidate>>> {
    let mut candidates: Vec<CoverCandidate> = Vec::new();

    for entry in std::fs::read_dir(dir)
        .with_context(|| format!("Failed to read directory: {}", dir.display()))?
    {
        let entry = entry?;
        let path = entry.path();

        if !path.is_file() {
            continue;
        }

        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };

        let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
            continue;
        };

        let stem_lower = stem.to_lowercase();

        let name_matches = PRIORITY_NAMES
            .iter()
            .any(|name| stem_lower == *name || stem_lower.starts_with(&format!("{}.", name)));

        let ext_matches = EXTENSIONS.contains(&ext.to_lowercase().as_str());

        if name_matches && ext_matches {
            match CoverCandidate::new(path) {
                Ok(candidate) => candidates.push(candidate),
                Err(e) => eprintln!("Warning: {}", e),
            }
        }
    }

    if candidates.is_empty() {
        return Ok(None);
    }

    // Sort by area descending
    candidates.sort_by(|a, b| b.area.cmp(&a.area));

    Ok(Some(candidates))
}

pub fn select_cover(candidates: Vec<CoverCandidate>, auto: bool) -> Result<CoverCandidate> {
    if candidates.len() == 1 || auto {
        return Ok(candidates.into_iter().next().unwrap());
    }

    // Check if there's a tie for the largest size
    let largest_area = candidates[0].area;
    let tied: Vec<_> = candidates
        .iter()
        .filter(|c| c.area == largest_area)
        .cloned()
        .collect();

    if tied.len() == 1 {
        return Ok(tied.into_iter().next().unwrap());
    }

    // Tie - ask user
    println!("\nMultiple candidate covers with same size:");
    for (i, candidate) in tied.iter().enumerate() {
        let (w, h) = candidate.dimensions;
        println!(
            "  [{}] {} ({}x{} = {}px)",
            i + 1,
            candidate.path.file_name().unwrap().to_str().unwrap(),
            w,
            h,
            candidate.area
        );
    }

    print!("Select one [1-{}]: ", tied.len());
    std::io::Write::flush(&mut std::io::stdout())?;

    let mut input = String::new();
    std::io::stdin().read_line(&mut input)?;

    let selection: usize = input.trim().parse().context("Invalid input")?;

    if selection < 1 || selection > tied.len() {
        bail!("Selection out of range");
    }

    Ok(tied[selection - 1].clone())
}
