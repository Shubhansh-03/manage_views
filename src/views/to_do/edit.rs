use actix_web::{HttpResponse, web};

use super::utils::return_state;
use crate::state::read_file;

use crate::json_serialization::to_do_item::ToDoItem;
use crate::processes::process_input;
use crate::to_do::to_do_factory;

pub async fn edit(to_do_item: web::Json<ToDoItem>) -> HttpResponse {
    let state = read_file("./state.json".into());
    let title_reference: &String = &to_do_item.title.clone();
    let title: String = to_do_item.title.clone();
    match &state.get(title_reference) {
        Some(result) => {
            let status = result.to_string().replace("\"", "");
            if status == to_do_item.status {
                return HttpResponse::Ok().json(return_state());
            }

            match to_do_factory(&status, title) {
                Err(_) => {
                    HttpResponse::BadRequest().json(format!("{} not accepted", status));
                }
                Ok(item) => {
                    process_input(item, "edit".into(), &state);
                }
            }
            HttpResponse::Ok().json(return_state())
        }
        None => HttpResponse::NotFound().json(format!("{} not in state", title_reference)),
    }
}
