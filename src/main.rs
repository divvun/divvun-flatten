use clap::Parser;
use std::io::{self, BufRead, BufReader};

#[derive(Parser)]
#[command(name = "divvun-flatten")]
#[command(about = "Extract phonological forms from vislcg3-analyzed text")]
struct Args {
    #[arg(long, default_value = "phon")]
    tag: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let stdin = io::stdin();
    let reader = BufReader::new(stdin.lock());
    
    let mut cohort_lines = Vec::new();
    
    for line in reader.lines() {
        let line = line?;
        
        if line.starts_with(':') {
            if !cohort_lines.is_empty() {
                process_cohort(&cohort_lines, &args.tag)?;
                cohort_lines.clear();
            }
            process_whitespace_line(&line)?;
            continue;
        }
        
        if line.is_empty() {
            if !cohort_lines.is_empty() {
                process_cohort(&cohort_lines, &args.tag)?;
                cohort_lines.clear();
            }
            continue;
        }
        
        if line.starts_with('"') && line.contains('>') {
            if !cohort_lines.is_empty() {
                process_cohort(&cohort_lines, &args.tag)?;
                cohort_lines.clear();
            }
            cohort_lines.push(line);
        } else {
            cohort_lines.push(line);
        }
    }
    
    if !cohort_lines.is_empty() {
        process_cohort(&cohort_lines, &args.tag)?;
    }
    
    Ok(())
}

fn process_cohort(lines: &[String], tag: &str) -> Result<(), Box<dyn std::error::Error>> {
    if lines.is_empty() {
        return Ok(());
    }
    
    let first_line = &lines[0];
    let mut main_readings = Vec::new();
    let mut found_phon = false;
    
    for line in lines.iter().skip(1) {
        if line.starts_with('\t') {
            let tag_pattern = format!("\"{}", tag);
            if line.contains(&tag_pattern) {
                main_readings.push(line);
            }
        }
    }
    
    if !main_readings.is_empty() {
        let first_reading = &main_readings[0];
        if let Some(phon_text) = extract_phon_text(first_reading, tag) {
            print!("{}", phon_text);
            found_phon = true;
        }
        
        if main_readings.len() > 1 {
            for reading in main_readings.iter().skip(1) {
                if extract_phon_text(reading, tag).is_some() {
                    eprintln!("Åtvaring: Ytterlegare hovudlesing med {}-tagg funnen i kohort", tag);
                }
            }
        }
    }
    
    if !found_phon {
        if let Some(word_form) = extract_word_form(first_line) {
            print!("<{}>", word_form);
            eprintln!("Åtvaring: Ingen {}-tagg funnen i kohort", tag);
        }
    }
    
    Ok(())
}

fn extract_phon_text(line: &str, tag: &str) -> Option<String> {
    let tag_pattern = format!("\"{}", tag);
    if let Some(start) = line.rfind(&tag_pattern) {
        let before_tag = &line[..start];
        if let Some(quote_start) = before_tag.rfind('"') {
            let phon_text = &before_tag[quote_start + 1..];
            return Some(phon_text.to_string());
        }
    }
    None
}

fn extract_word_form(line: &str) -> Option<String> {
    if let Some(start) = line.find('"') {
        if let Some(end) = line[start + 1..].find('"') {
            let word_form = &line[start + 1..start + 1 + end];
            if word_form.starts_with('<') && word_form.ends_with('>') {
                return Some(word_form[1..word_form.len() - 1].to_string());
            }
        }
    }
    None
}

fn process_whitespace_line(line: &str) -> Result<(), Box<dyn std::error::Error>> {
    if line.len() > 1 {
        let content = &line[1..];
        let processed = content
            .replace("\\n", "\n")
            .replace("\\t", "\t");
        print!("{}", processed);
    }
    Ok(())
}