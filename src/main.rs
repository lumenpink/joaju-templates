use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(
    name = "joaju-templates",
    about = "Sovereign academic Typst templates and CSL citation styles manager",
    version
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// List all embedded templates and CSL styles
    List,

    /// Show or export a template content
    Show {
        /// Template or style name (e.g. 'ufsc', 'abnt', 'vancouver')
        name: String,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::List => {
            println!("Available Typst Templates:");
            for t in joaju_templates::list_templates() {
                println!("  - {}", t);
            }
            println!("\nAvailable CSL Citation Styles:");
            for c in joaju_templates::list_csl_styles() {
                println!("  - {}", c);
            }
        }
        Commands::Show { name } => {
            if let Some(content) = joaju_templates::get_template(&name) {
                print!("{}", content);
            } else if let Some(content) = joaju_templates::get_csl(&name) {
                print!("{}", content);
            } else if name == "referencias.bib" || name == "bib" {
                print!("{}", joaju_templates::referencias_bib());
            } else {
                eprintln!("Template ou estilo '{}' não encontrado.", name);
                std::process::exit(1);
            }
        }
    }
}
