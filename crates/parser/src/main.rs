use std::{error::Error};

// a lot of this code is vivian's im just trying to figure it out

const LYRICS: &str = include_str!("../../../lyrics/5 Seconds of Summer - Red Desert.lrc");

fn main() -> Result<(), Box<dyn Error>> {
    let mut title: &str = "";
    let mut artist: &str = "";
    let mut album: &str = "";
    let mut author: &str = "";
    let mut lyricist: &str = "";
    let mut length: &str = "";
    let mut by: &str = "";
    let mut offset: &str = "";
    let mut tool: &str = "";
    let mut tool_version: &str = "";
    let mut timestamp: &str = "";
    
    // split file into lines
    let lines = LYRICS.lines();
    
    // iterate through lines
    for line in lines {
        // check if it starts with `[`
        if line.starts_with("[") {
            // shadow line to move indexes `-1`
            let line = &line[1..];
            // find length of tag
            let tag_length = line.find(":").expect("All tags much have at least one `:`");
            
            // kril
            let end_bracket = line.find(']').expect("All brackets must be closed");
            
            // get tag
            let tag = &line[0..tag_length];
        
            match tag {
                "ti" => { title = &line[tag_length + 1..end_bracket] }
                "ar" => { artist = &line[tag_length + 1..end_bracket] }
                "al" => { album = &line[tag_length + 1..end_bracket] }
                "au" => { author = &line[tag_length + 1..end_bracket] }
                "ly" => { lyricist = &line[tag_length + 1..end_bracket] }
                "length" => { length = &line[tag_length + 1..end_bracket] }
                "by" => { by = &line[tag_length + 1..end_bracket] }
                "offset" => { offset = &line[tag_length + 1..end_bracket] }
                "re" => { tool = &line[tag_length + 1..end_bracket] }
                "tool" => { tool = &line[tag_length + 1..end_bracket] }
                "ve" => { tool_version = &line[tag_length + 1..end_bracket] }
                impl_timestamp if timestamp.parse::<u8>().ok().is_some() => { print!("{}", &line[end_bracket +1..]) }
                _ => {  }
            }
            
            // println!("{}", timestamp)
        } else {
            // print invalid lines, likely invalid meta or blank lines
            println!("Invalid line {line}")
        }
    }
    
    println!("Title: {}", title);    
    println!("Artist: {}", artist);
    println!("Album: {}", album);
    println!("Author: {}", author);
    println!("Lyricist: {}", lyricist);
    println!("Length: {}", length);
    println!("LRC By: {}", by);
    println!("Offset [ms]: {}", offset);
    println!("LRC Tool: {}", tool);
    println!("LRC Tool Version: {}", tool_version);

    Ok(())
}