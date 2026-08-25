use serde_json::{json, Value};

pub fn get_tool_declarations() -> Vec<Value> {
    vec![
        json!({
            "name": "query_nearby_locations",
            "description": "Search for locations near the user filtered by sensory conditions. Use when the user wants suggestions for where to go.",
            "parameters": {
                "type": "OBJECT",
                "properties": {
                    "categories": {
                        "type": "ARRAY",
                        "items": { "type": "STRING" },
                        "description": "e.g. cafe, park, library, mall, bookstore"
                    },
                    "max_sensory_score": {
                        "type": "INTEGER",
                        "description": "0-100. Lower = calmer. 30=very quiet, 50=moderate"
                    },
                    "radius_km": {
                        "type": "NUMBER",
                        "description": "Search radius in km, default 3.0"
                    }
                },
                "required": ["categories"]
            }
        }),

        json!({
            "name": "get_live_sensory_score",
            "description": "Get the current real-time sensory score for a specific location. Use when asked 'is X busy right now?' or 'what is it like at Y?'",
            "parameters": {
                "type": "OBJECT",
                "properties": {
                    "location_name": {
                        "type": "STRING",
                        "description": "Name of the location to look up"
                    }
                },
                "required": ["location_name"]
            }
        }),

        json!({
            "name": "get_location_trend",
            "description": "Get historical trend data showing when a location is typically quietest. Use for 'best time to visit' questions.",
            "parameters": {
                "type": "OBJECT",
                "properties": {
                    "location_name": {
                        "type": "STRING"
                    }
                },
                "required": ["location_name"]
            }
        }),

        json!({
            "name": "get_user_favourites",
            "description": "Get the user's starred locations with current scores. Use when user mentions their usual spots or favourite places.",
            "parameters": {
                "type": "OBJECT",
                "properties": {
                    "max_score_filter": {
                        "type": "INTEGER",
                        "description": "Only return favourites below this score"
                    }
                }
            }
        }),

        json!({
            "name": "plan_quiet_route",
            "description": "Plan a walking route between two points minimising noise. Use when user wants to travel between places.",
            "parameters": {
                "type": "OBJECT",
                "properties": {
                    "from_place": { "type": "STRING" },
                    "to_place":   { "type": "STRING" }
                },
                "required": ["from_place", "to_place"]
            }
        }),

        json!({
            "name": "get_calm_feed",
            "description": "Get the live feed of calmest locations nearby right now. Use for general 'what is calm near me' questions.",
            "parameters": {
                "type": "OBJECT",
                "properties": {
                    "limit": {
                        "type": "INTEGER",
                        "description": "How many results, default 5"
                    }
                }
            }
        })
    ]
}
