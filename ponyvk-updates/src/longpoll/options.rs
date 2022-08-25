use crate::longpoll::request::RequestData;

pub struct LongPollOptions {
    url: String,
    data: RequestData,
}

impl Default for LongPollOptions {
    fn default() -> Self {
        Self::new()
    }
}

impl LongPollOptions {
    pub fn new() -> Self {
        Self {
            url: String::new(),
            data: RequestData {
                act: "a_check".into(),
                key: String::new(),
                ts: String::new(),
                wait: 25,
                mode: None,
                version: None,
            },
        }
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    pub fn url_mut(&mut self) -> &mut String {
        &mut self.url
    }

    #[inline]
    pub fn data(&self) -> &RequestData {
        &self.data
    }

    #[inline]
    pub fn data_mut(&mut self) -> &mut RequestData {
        &mut self.data
    }
}
