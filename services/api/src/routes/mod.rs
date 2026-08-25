pub mod locations;
pub mod reports;
pub mod guardian;
pub mod chat;
pub mod favourites;
pub mod websocket;
pub mod ai;
pub mod users;

use actix_web::web;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api")
            .service(locations::get_locations)
            .service(locations::get_location_by_id)
            .service(reports::create_report)
            .service(reports::confirm_report)
            .service(reports::get_reports_for_location)
            .service(guardian::location_ping)
            .service(guardian::trigger_panic)
            .service(guardian::setup_guardian)
            .service(guardian::get_live_location)
            .service(guardian::get_todays_route)
            .service(favourites::add_favourite)
            .service(favourites::remove_favourite)
            .service(favourites::get_favourites)
            .service(chat::chat_message)
            .service(ai::nl_search)
            .service(ai::get_briefing)
            .service(users::upsert_profile)
            .service(users::get_profile)
            .service(users::subscribe_push)
            .service(websocket::dashboard_ws)
    );
}
