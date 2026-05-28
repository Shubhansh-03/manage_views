use crate::to_do::ItemTypes;
use actix_web::{HttpRequest, HttpResponse, Responder, http::StatusCode};
use serde::Serialize;

use crate::to_do::structs::base::Base;

#[derive(Serialize)]
pub struct ToDoItems {
    pub pending_items: Vec<Base>,
    pub done_items: Vec<Base>,
    pub pending_item_count: i8,
    pub done_item_count: i8,
}

impl ToDoItems {
    pub fn new(input_items: Vec<ItemTypes>) -> ToDoItems {
        let mut pending_items = Vec::new();
        let mut done_items = Vec::new();

        for item in input_items {
            match item {
                ItemTypes::Pending(item) => pending_items.push(item.super_struct),
                ItemTypes::Done(item) => done_items.push(item.super_struct),
            };
        }
        let pending_item_count = pending_items.len() as i8;
        let done_item_count = done_items.len() as i8;

        ToDoItems {
            pending_items,
            done_items,
            pending_item_count,
            done_item_count,
        }
    }
}

impl Responder for ToDoItems {
    type Body = String;

    /// Convert self to `HttpResponse`
    fn respond_to(self, _req: &HttpRequest) -> HttpResponse<Self::Body> {
        let body = serde_json::to_string(&self).unwrap();
        HttpResponse::with_body(StatusCode::OK, body)
    }
}
