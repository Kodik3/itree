use clap::Parser;
use std::fs;
use std::path::{Path, PathBuf};
use globset::{Glob, GlobSetBuilder};

#[derive(Parser, Debug)]
struct Args {
    #[arg(default_value = ".")]
    path: String,

    #[arg(short, long)]
    ignore: Vec<String>,

    #[arg(short = 'p', long)]
    ignore_paths: Vec<String>,

    #[arg(short, long)]
    depth: Option<usize>,

    #[arg(short, long)]
    all: bool,
}

fn go_tree(
    path: &Path,
    ignore_glob: &globset::GlobSet,
    ignore_paths: &[PathBuf],
    depth: Option<usize>,
    all: bool,
    prefix: &str,
) -> (usize, usize) {
    if depth == Some(0) {
        return (0, 0);
    }

    let mut entries: Vec<_> = match fs::read_dir(path) {
        Ok(entries) => entries
            .filter_map(|e| e.ok())
            .filter(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                if !all && name.starts_with('.') { return false; }
                let full_path = e.path();
                let ignore_name = ignore_glob.is_match(&name) || ignore_glob.is_match(&full_path);
                let ignore_path = ignore_paths.iter().any(|p| full_path == *p);
                !ignore_name && !ignore_path
            })
            .collect(),
        Err(e) => {
            eprintln!("Read error on {}: {}", path.display(), e);
            return (0, 0);
        }
    };

    entries.sort_by_key(|e| {
        let is_dir = e.file_type().map(|f| f.is_dir()).unwrap_or(false);
        (!is_dir, e.file_name())
    });

    let len = entries.len();

    let mut dirs: usize = 0;
    let mut files: usize = 0;

    for (i, entry) in entries.into_iter().enumerate() {
        let Ok(file_type) = entry.file_type() else { continue; };

        let name = entry.file_name().to_string_lossy().into_owned();

        let is_last = i == len - 1;

        let branch = if is_last { "└── " } else { "├── " };

        if file_type.is_symlink() {
            let target = fs::read_link(entry.path())
                .map(|t| format!(" -> {}", t.display()))
                .unwrap_or_default();
            println!("{}{}{}{}", prefix, branch, name, target);
            files += 1;
            continue;
        }
        
        println!("{}{}{}", prefix, branch, name);

        if file_type.is_dir() {
            dirs += 1;
            let new_prefix = if is_last {
                format!("{}    ", prefix)
            } else {
                format!("{}│   ", prefix)
            };

            let (sub_dirs, sub_files) = go_tree(
                &entry.path(),
                ignore_glob,
                ignore_paths,
                depth.map(|d| d - 1),
                all,
                &new_prefix
            );

            dirs += sub_dirs;
            files += sub_files;
        } else {
            files += 1;
        }
    }

    (dirs, files)
}


fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let full_path = fs::canonicalize(Path::new(&args.path))?;

    let mut builder = GlobSetBuilder::new();

    for pattern in &args.ignore {
        builder.add(Glob::new(pattern)?);
    }

    let ignore_glob = builder.build()?;

    let ignore_paths: Vec<PathBuf> = args.ignore_paths
        .iter()
        .filter_map(|p| {
            let full = full_path.join(p);
            match fs::canonicalize(&full) {
                Ok(path) => Some(path),
                Err(_) => {
                    eprintln!("Warning: ignore path not found: {}", full.display());
                    None
                }
            }
        })
        .collect();

    println!("{}", full_path.display());
    let (dirs, files) = go_tree(&full_path, &ignore_glob, &ignore_paths, args.depth, args.all, "");
    
    if dirs == 0 && files == 0 {
        return Ok(());
    }

    println!("\n{} directories, {} files", dirs, files);

    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}