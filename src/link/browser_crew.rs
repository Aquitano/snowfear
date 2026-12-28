//! The browser keeps its own, origin-local crew identity. Web Locks serialize
//! the final compare-and-save across tabs without locking while fetching a map.
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use super::{CARD_BYTES, Card, browser::text, name};
pub use super::{Edit, LIMIT};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch)]
    async fn snowfearSaveCrew(previous: Option<String>, data: &str) -> Result<(), JsValue>;
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Contacts {
    key: serde_json::Value,
    mine: String,
    friends: Vec<String>,
}

#[derive(Clone)]
pub struct Book {
    data: String,
    mine: String,
    friends: Vec<String>,
    name: String,
    names: Vec<String>,
}

impl Book {
    pub(super) fn data(&self) -> &str {
        &self.data
    }
    pub(super) fn invite(&self) -> &str {
        &self.mine
    }
    pub(super) fn friend(&self, index: usize) -> &str {
        &self.friends[index]
    }
    pub fn len(&self) -> usize {
        self.friends.len()
    }
    pub fn card(&self) -> Card {
        Card::new(&self.mine)
    }
    pub fn name(&self) -> String {
        self.name.clone()
    }
    pub fn names(&self) -> Vec<String> {
        self.names.clone()
    }
}

async fn peer(code: &str) -> Result<String> {
    ensure!(code.len() <= CARD_BYTES, "long invite");
    text("peer", 0, code).await
}

fn call_sign(key: &str) -> Result<String> {
    let digits = key.strip_prefix("nodekey:").context("invalid peer")?;
    let mut bytes = [0; 32];
    for (byte, pair) in bytes.iter_mut().zip(digits.as_bytes().chunks_exact(2)) {
        *byte = u8::from_str_radix(std::str::from_utf8(pair)?, 16)?;
    }
    Ok(name(bytes))
}

pub async fn edit(change: Edit, expected: Option<&Book>) -> Result<Option<Book>> {
    let storage = web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .context("storage unavailable")?;
    let stored = storage
        .get_item("snowfear.crew.v1")
        .ok()
        .context("storage unavailable")?;
    if let Some(previous) = expected {
        ensure!(
            stored.as_deref() == Some(previous.data()),
            "crew changed in another tab"
        );
    }
    let mut contacts: Contacts = match &stored {
        Some(data) => serde_json::from_str(data)?,
        None if matches!(change, Edit::Read) => return Ok(None),
        None if matches!(change, Edit::Prepare) => {
            serde_json::from_str(&text("identity", 0, "").await?)?
        }
        None => anyhow::bail!("missing crew"),
    };
    ensure!(contacts.friends.len() <= LIMIT, "too many contacts");
    if let Edit::Forget(index) = change {
        ensure!(index < contacts.friends.len(), "missing friend");
        contacts.friends.remove(index);
    }
    if let Edit::Add(card) = change {
        let code = card.code()?;
        if !contacts.friends.iter().any(|friend| friend == code) {
            ensure!(contacts.friends.len() < LIMIT, "crew full");
            contacts.friends.push(code.into());
        }
    }
    let mine = peer(&contacts.mine).await?;
    let name = call_sign(&mine)?;
    let mut keys = vec![mine];
    let mut names = vec![];
    for friend in &contacts.friends {
        let key = peer(friend).await?;
        ensure!(!keys.contains(&key), "duplicate friend");
        names.push(call_sign(&key)?);
        keys.push(key);
    }
    let data = serde_json::to_string(&contacts)?;
    if stored.as_ref() != Some(&data) {
        snowfearSaveCrew(stored, &data)
            .await
            .map_err(|_| anyhow::anyhow!("could not save crew"))?;
    }
    Ok(Some(Book {
        data,
        mine: contacts.mine,
        friends: contacts.friends,
        name,
        names,
    }))
}
