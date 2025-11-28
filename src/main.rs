use clap::Parser;
use miette::IntoDiagnostic;

#[derive(clap::Parser)]
#[command(version)]
struct Args {
    /// Name
    name: String,
    /// Email
    email: String,
}

fn main() -> miette::Result<()> {
    let args = Args::parse();

    let conn = rusqlite::Connection::open("./db.sqlite").into_diagnostic()?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS users (name TEXT NOT NULL, email TEXT NOT NULL)",
    )
    .into_diagnostic()?;

    let n = conn
        .execute("INSERT INTO users VALUES (?, ?)", [&args.name, &args.email])
        .into_diagnostic()?;

    if n < 1 {
        eprintln!("Somehow didn't insert any rows, that shouldn't be possible!");
        std::process::exit(1);
    }

    println!("Inserted '{}' ({})", args.name, args.email);

    Ok(())
}
