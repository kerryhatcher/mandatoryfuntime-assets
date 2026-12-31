//! Session-scoped additions to a public catalog. No credentials in either catalog.
use super::{
    Asset, AssetClient, Client, Duration, Error, HashMap, Interior, Url, receive, valid_size_digest,
};
use serde::{Deserialize, Serialize};

/// A self-contained payload from the authenticated server's release index.
#[derive(Deserialize, Serialize)]
pub struct ProtectedAsset {
    pub parcel: String,
    pub asset: String,
    /// Opaque single-segment object name, without a query string.
    pub object: String,
    pub bytes: u64,
    pub sha256: String,
    #[serde(default)]
    pub attachments: Vec<Attachment>,
}

/// An optional interior of a public shell or group.
#[derive(Deserialize, Serialize)]
pub struct Attachment {
    pub parcel: String,
    pub asset: String,
    pub exterior: String,
    pub translation_m: [f32; 3],
}

/// Keep public cache handles alive while in use. Drop protected bytes on disconnect.
pub enum Fetched {
    Public(Asset),
    Protected(Vec<u8>),
}

/// An authorized view of a public client. Drop the view when the session ends.
pub struct AssetSession<'a, F> {
    public: &'a AssetClient,
    bucket: Url,
    entries: HashMap<String, HashMap<String, ProtectedAsset>>,
    links: HashMap<String, HashMap<String, Vec<Interior>>>,
    authorize: F,
    http: Client,
}

fn appearance_format(id: &str) -> Option<&'static str> {
    match id {
        "artwork" | "signage" => Some("glb"),
        "names" => Some("json"),
        _ => None,
    }
}

impl AssetClient {
    /// Add a private bucket prefix ending in "/" and an authenticated index.
    /// The callback asks the server for a fresh signed GET URL by object name.
    /// Return None on denial. Public URLs still come from the pinned catalog.
    ///
    /// ```
    /// use mft_assets::{AssetClient, Error, Fetched, ProtectedAsset};
    /// async fn load<F: Future<Output = Option<String>>>(
    ///     client: &AssetClient,
    ///     bucket: &str,
    ///     authorized: Vec<ProtectedAsset>,
    ///     sign: impl Fn(String) -> F,
    ///     parcel: &str,
    ///     id: &str,
    /// ) -> Result<Fetched, Error> {
    ///     let session = client.with_protected(bucket, authorized, sign)?;
    ///     session.fetch(parcel, id).await
    /// }
    /// ```
    /// # Errors
    /// Rejects unsafe prefixes, ambiguous entries and invalid attachment targets.
    pub fn with_protected<F, Fut>(
        &self,
        bucket: &str,
        entries: impl IntoIterator<Item = ProtectedAsset>,
        authorize: F,
    ) -> Result<AssetSession<'_, F>, Error>
    where
        F: Fn(String) -> Fut,
        Fut: Future<Output = Option<String>>,
    {
        let bucket = Url::parse(bucket).map_err(|_| Error::Invalid)?;
        let local =
            cfg!(test) && bucket.scheme() == "http" && bucket.host_str() == Some("127.0.0.1");
        if !(bucket.scheme() == "https" || local)
            || !bucket.path().ends_with('/')
            || bucket.query().is_some()
            || bucket.fragment().is_some()
            || !bucket.username().is_empty()
            || bucket.password().is_some()
        {
            return Err(Error::Invalid);
        }
        let mut session = AssetSession {
            public: self,
            bucket,
            entries: HashMap::new(),
            links: HashMap::new(),
            authorize,
            http: Client::builder()
                .timeout(Duration::from_secs(120))
                .connect_timeout(Duration::from_secs(10))
                .redirect(reqwest::redirect::Policy::none())
                .build()?,
        };
        for mut item in entries {
            let parcel = session.canonical(&item.parcel).to_owned();
            let appearance = appearance_format(&item.asset);
            if appearance.is_some() && (parcel != item.parcel || !item.attachments.is_empty()) {
                return Err(Error::Invalid);
            }
            if parcel.is_empty()
                || item.asset.is_empty()
                || self
                    .entry(&parcel, &item.asset)
                    .is_ok_and(|entry| appearance != Some(&entry.format))
                || !valid_size_digest(item.bytes, &item.sha256)
                || item.object.is_empty()
                || item.object == "."
                || item.object == ".."
                || !item
                    .object
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
            {
                return Err(Error::Invalid);
            }
            for link in item.attachments.drain(..) {
                let host = session.canonical(&link.parcel).to_owned();
                self.entry(&host, &link.asset)?;
                if link.exterior.is_empty() || !link.translation_m.iter().all(|v| v.is_finite()) {
                    return Err(Error::Invalid);
                }
                session
                    .links
                    .entry(host)
                    .or_default()
                    .entry(link.asset)
                    .or_default()
                    .push(Interior {
                        parcel: parcel.clone(),
                        asset: item.asset.clone(),
                        exterior: link.exterior,
                        translation_m: link.translation_m,
                    });
            }
            if session
                .entries
                .entry(parcel)
                .or_default()
                .insert(item.asset.clone(), item)
                .is_some()
            {
                return Err(Error::Invalid);
            }
        }
        Ok(session)
    }
}

impl<F, Fut> AssetSession<'_, F>
where
    F: Fn(String) -> Fut,
    Fut: Future<Output = Option<String>>,
{
    fn canonical<'a>(&'a self, parcel: &'a str) -> &'a str {
        self.public
            .parcel(parcel)
            .map_or(parcel, |(key, _)| key.as_str())
    }

    /// Discover public and authorized optional interiors without downloading.
    /// # Errors
    /// Returns a lookup error for an unknown public shell or group.
    pub fn interiors(&self, parcel: &str, id: &str) -> Result<Vec<Interior>, Error> {
        let mut links = self.public.interiors(parcel, id)?.to_vec();
        if let Some(extra) = self
            .links
            .get(self.canonical(parcel))
            .and_then(|p| p.get(id))
        {
            links.extend_from_slice(extra);
        }
        Ok(links)
    }

    fn protected(&self, parcel: &str, id: &str) -> Option<&ProtectedAsset> {
        let key = if appearance_format(id).is_some() {
            parcel
        } else {
            self.canonical(parcel)
        };
        self.entries.get(key)?.get(id)
    }

    /// Use the public shared-texture variant when available.
    /// Protected payloads are self-contained.
    /// # Errors
    /// Same as [`Self::fetch`].
    pub async fn fetch_runtime(&self, parcel: &str, id: &str) -> Result<Fetched, Error> {
        if self.protected(parcel, id).is_none() {
            return self
                .public
                .fetch_runtime(parcel, id)
                .await
                .map(Fetched::Public);
        }
        self.fetch(parcel, id).await
    }

    /// Fetch by logical identity. Protected failures never fall back to public storage.
    /// # Errors
    /// Returns lookup, offline, authorization, transport or integrity errors.
    pub async fn fetch(&self, parcel: &str, id: &str) -> Result<Fetched, Error> {
        let Some(item) = self.protected(parcel, id) else {
            return self.public.fetch(parcel, id).await.map(Fetched::Public);
        };
        if self.public.options.offline {
            return Err(Error::Offline);
        }
        let _permit = self
            .public
            .requests
            .acquire()
            .await
            .map_err(|_| Error::Invalid)?;
        let signed = (self.authorize)(item.object.clone())
            .await
            .ok_or(Error::Denied)?;
        let url = Url::parse(&signed).map_err(|_| Error::Invalid)?;
        let mut expected = self.bucket.join(&item.object).map_err(|_| Error::Invalid)?;
        expected.set_query(url.query());
        if url.query().is_none_or(str::is_empty) || url != expected {
            return Err(Error::Invalid);
        }
        let mut data = Vec::new();
        let response = self
            .http
            .get(url)
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|e| Error::Http(e.without_url()))?;
        receive(
            response,
            item.bytes,
            &item.sha256,
            &mut data,
            &mut |_, _| {},
        )
        .await
        .map_err(|e| match e {
            Error::Http(err) => Error::Http(err.without_url()),
            other => other,
        })?;
        Ok(Fetched::Protected(data))
    }
}

#[cfg(test)]
mod tests;
