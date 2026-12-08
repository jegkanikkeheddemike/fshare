use gpui_kit::Global;

#[derive(Debug, Clone)]
pub struct FShareApi {
    client: reqwest::Client,
    origin: String,
}

#[derive(serde::Deserialize, Debug)]
pub struct EntryInfo {
    pub relative_name: String,
    pub is_dir: bool,
}

#[derive(serde::Deserialize)]
pub struct DirResp {
    entries: Vec<EntryInfo>,
}

impl FShareApi {
    pub fn new() -> Self {
        Self {
            origin: "https://f-skipper.com".into(),
            client: reqwest::Client::new(),
        }
    }

    pub async fn get_dir(&self, path: &str) -> Option<Vec<EntryInfo>> {
        println!("Getting dir: {path}");
        let resp = self
            .client
            .get(format!("{}/dir{path}", &self.origin))
            .send()
            .await
            .unwrap();
        if !resp.status().is_success() {
            println!("Failed to get dir with err: {:#?}", resp);
            return None;
        }

        let dir: DirResp = resp.json().await.unwrap();
        return Some(dir.entries);
    }
}

impl Global for FShareApi {}
