db = db.getSiblingDB('neuronavigator');

db.createCollection('locations');
db.createCollection('users');
db.createCollection('favourites');
db.createCollection('push_subscriptions');

db.locations.createIndex({ coordinates: '2dsphere' });
db.locations.createIndex({ category: 1 });
db.locations.createIndex({ 'live_scores.overall': 1 });

db.users.createIndex({ clerk_id: 1 }, { unique: true });
db.users.createIndex({ email: 1 });

db.favourites.createIndex({ user_id: 1, location_id: 1 }, { unique: true });
db.favourites.createIndex({ user_id: 1, added_at: -1 });

db.push_subscriptions.createIndex({ user_id: 1 });

// seed a few Mumbai locations for demo
db.locations.insertMany([
  {
    name: 'Prithvi Theatre Café',
    category: 'cafe',
    coordinates: { type: 'Point', coordinates: [72.8258, 19.0998] },
    address: 'Juhu Church Rd, Juhu, Mumbai',
    attributes: { background_music: 'sometimes', seating: 'ample', floor_count: 1 },
    live_scores: { sound: 2.0, crowd: 1.5, lighting: 2.0, overall: 18, last_updated: new Date() }
  },
  {
    name: 'Crossword Bookstores',
    category: 'bookstore',
    coordinates: { type: 'Point', coordinates: [72.8282, 19.0586] },
    address: 'Kemps Corner, Mumbai',
    attributes: { background_music: 'no', seating: 'limited', floor_count: 2 },
    live_scores: { sound: 1.5, crowd: 1.2, lighting: 2.5, overall: 22, last_updated: new Date() }
  },
  {
    name: 'Bandstand Promenade',
    category: 'park',
    coordinates: { type: 'Point', coordinates: [72.8156, 19.0503] },
    address: 'Bandstand, Bandra West, Mumbai',
    attributes: { outdoor: true, natural_lighting: true },
    live_scores: { sound: 3.0, crowd: 2.5, lighting: 1.0, overall: 28, last_updated: new Date() }
  },
  {
    name: 'British Council Library',
    category: 'library',
    coordinates: { type: 'Point', coordinates: [72.8310, 18.9390] },
    address: 'NCPA, Nariman Point, Mumbai',
    attributes: { background_music: 'no', seating: 'ample', ac: true },
    live_scores: { sound: 1.0, crowd: 1.0, lighting: 3.0, overall: 15, last_updated: new Date() }
  }
]);
