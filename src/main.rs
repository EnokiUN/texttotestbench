use std::env;

use anyhow::Context;

fn main() -> Result<(), anyhow::Error> {
    let mut args = env::args().skip(1);
    let text = args.next().context("Couldn't find passed argument")?;
    let bitwidth: u32 = args
        .next()
        .map_or_else(|| Ok(1), |w| w.parse())
        .context("Invalid value for bitwidth")?;
    let varname = args.next().unwrap_or_else(|| "x".to_string());

    for c in text.chars() {
        (0..8).rev().for_each(|i| {
            print!(
                "#{} {}={}; ",
                bitwidth,
                varname,
                ((c as u8) & (1 << i)) >> i
            );
        });
        println!("// {}", c);
    }

    Ok(())
}
