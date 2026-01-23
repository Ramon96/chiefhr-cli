use crate::models::{Project, TimeEntry};
use reqwest::Client;
use std::error::Error;

pub struct ChiefClient {
    base_url: String,
    client: Client,
    token: String,
}

impl ChiefClient {
    pub fn new(base_url: String, token: String) -> Self {
        Self {
            base_url,
            client: Client::new(),
            token,
        }
    }

    fn get_request(&self, endpoint: &str) -> reqwest::RequestBuilder {
        self.client
            .get(format!("{}{}", self.base_url, endpoint))
            .header("Cookie", &self.token)
            .header("Accept", "application/json")
    }

    pub async fn get_projects(&self) -> Result<Vec<Project>, Box<dyn Error>> {
        let res = self.get_request("projects").send().await?;
        let res = res.error_for_status()?;

        // 🔍 DEBUG: Print the raw JSON to see what is wrong!
        let text = res.text().await?;
        println!("🔍 RAW PROJECTS JSON: {}", text);

        // Now try to parse that text
        let projects: Vec<Project> = serde_json::from_str(&text)?;
        Ok(projects)
    }

    pub async fn get_time_entries(
        &self,
        from: &str,
        to: &str,
    ) -> Result<Vec<TimeEntry>, Box<dyn Error>> {
        let endpoint = format!("timeentries?from={}&to={}", from, to);
        let res = self.get_request(&endpoint).send().await?;
        let res = res.error_for_status()?;

        // 🔍 DEBUG: Print the raw JSON
        let text = res.text().await?;
        println!("🔍 RAW ENTRIES JSON: {}", text);

        let entries: Vec<TimeEntry> = serde_json::from_str(&text)?;
        Ok(entries)
    }
}
