//! Read a parcel's YAML frontmatter and Markdown as text, never as executable content.
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::{fs, path::Path};

#[derive(Deserialize)]
pub(crate) struct Article {
    schema: u32,
    parcel: String,
    pub title: String,
    pub address: String,
    pub aliases: Vec<String>,
    tags: Vec<String>,
    sources: Vec<Source>,
    images: Vec<Image>,
}

#[derive(Deserialize)]
struct Source {
    title: String,
}

#[derive(Deserialize)]
struct Image {
    alt: String,
    creator: String,
}

pub(crate) fn parse<'a>(text: &'a str, parcel: &str) -> Result<(Article, &'a str)> {
    let (yaml, body) = text
        .strip_prefix("---\n")
        .and_then(|s| s.split_once("\n---\n"))
        .context("missing wiki frontmatter")?;
    let article: Article = serde_yaml_ng::from_str(yaml)?;
    ensure!(
        article.schema == 1 && article.parcel == parcel && !body.trim().is_empty(),
        "invalid wiki for {parcel}"
    );
    Ok((article, body))
}

pub fn read(path: &Path, parcel: &str) -> Result<String> {
    let text = fs::read_to_string(path)?.replace("\r\n", "\n");
    let (article, body) = parse(&text, parcel)?;
    let mut fields = vec![article.title, article.address];
    fields.extend(article.aliases);
    fields.extend(article.tags);
    fields.push(body.trim().to_owned());
    fields.extend(article.sources.into_iter().map(|s| s.title));
    for image in article.images {
        fields.extend([image.alt, image.creator]);
    }
    Ok(fields.join("\n"))
}
