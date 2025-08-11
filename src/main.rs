use anyhow::Result as AnyResult;

mod account;

fn main() -> AnyResult<()> {
    let path = input_file().expect("failed to read input file");

    let mut rdr = csv::ReaderBuilder::new()
        .trim(csv::Trim::All)
        .from_path(&path)?;

    let accts = account::Accounts::from_iter(rdr.records())?;

    let mut wtr = csv::Writer::from_writer(std::io::stdout());
    wtr.write_record(&["client", "available", "held", "total", "locked"])?;

    for (client, acct) in accts {
        wtr.write_record(&[
            client.to_string(),
            format!("{:.4}", acct.available),
            format!("{:.4}", acct.held),
            format!("{:.4}", acct.total()),
            format!("{}", acct.locked),
        ])?;
    }

    wtr.flush()?;

    Ok(())
}

fn input_file() -> Result<String, String> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        return Err("Expected an input file argument, found none".into());
    }

    Ok(args[1].to_string())
}
