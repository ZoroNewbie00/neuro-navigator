use mongodb::{Client, Collection, Database};
use mongodb::bson::{doc, Document};

pub struct MongoDb {
    pub client: Client,
    pub db: Database,
}

impl MongoDb {
    pub fn new(client: Client) -> Self {
        let db = client.database("neuronavigator");
        MongoDb { client, db }
    }

    pub fn locations(&self) -> Collection<crate::models::Location> {
        self.db.collection("locations")
    }

    pub fn users(&self) -> Collection<Document> {
        self.db.collection("users")
    }

    pub fn favourites(&self) -> Collection<crate::models::Favourite> {
        self.db.collection("favourites")
    }

    pub fn push_subscriptions(&self) -> Collection<Document> {
        self.db.collection("push_subscriptions")
    }
}
