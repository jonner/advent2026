use anyhow::anyhow;

fn main() {
    tracing_subscriber::fmt::init();
    let infile = std::env::args()
        .nth(1)
        .expect("Please provide input file as an argument");
    let contents = std::fs::read_to_string(infile).expect("Failed to read file");
    let params: Params = parse_params(&contents).expect("Failed to parse params");
    let seed = extend_seed(&params);
    let password = seed
        .chars()
        .skip(params.start - 1)
        .take(params.length)
        .collect::<String>();

    println!("Part 1: {password}");
}

#[tracing::instrument(ret, level = "debug")]
fn parse_params(input: &str) -> anyhow::Result<Params> {
    let mut lines = input.lines();
    Ok(Params {
        seed: lines
            .next()
            .and_then(|line| line.strip_prefix("Seed: "))
            .ok_or_else(|| anyhow!("Failed to get seed line"))?
            .to_string(),
        start: lines
            .next()
            .and_then(|line| line.strip_prefix("Password start: "))
            .ok_or_else(|| anyhow!("Failed to get start line"))?
            .parse()?,
        length: lines
            .next()
            .and_then(|line| line.strip_prefix("Password length: "))
            .ok_or_else(|| anyhow!("Failed to get length line"))?
            .parse()?,
    })
}

#[tracing::instrument(ret, level = "debug")]
fn extend_seed(params: &Params) -> String {
    let mut seed = params.seed.to_string();
    let mut idx = 0;
    while seed.len() < (params.start + params.length) {
        let extension: String = seed.chars().skip(idx).take(idx + 1).collect();
        seed.extend(extension.chars().rev());
        tracing::debug!(idx, seed);
        idx += 1;
    }
    seed
}

#[derive(Debug)]
struct Params {
    seed: String,
    start: usize,
    length: usize,
}

#[cfg(test)]
mod test {
    use super::*;

    const INPUT: &str = "Seed: abcde
Password start: 60
Password length: 8
";
    #[test]
    fn test_parsing() {
        _ = tracing_subscriber::fmt::try_init();
        let params = parse_params(INPUT).expect("Failed to parse");
        assert_eq!(params.seed, "abcde".to_string());
        assert_eq!(params.start, 60);
        assert_eq!(params.length, 8);
    }

    #[test]
    fn test_extend_seed() {
        _ = tracing_subscriber::fmt::try_init();
        let params = parse_params(INPUT).expect("Failed to parse");
        let seed = extend_seed(&params);
        assert!(seed.starts_with(
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc"
        ));
        assert_eq!(
            seed.chars()
                .skip(params.start - 1)
                .take(params.length)
                .collect::<String>(),
            "dceacbed".to_string()
        );
    }
}
