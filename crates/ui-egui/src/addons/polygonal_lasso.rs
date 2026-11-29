use add_vector_tools::addons::polygonal_lasso;
use craft::menu::Node;
use serde_json::json;

use crate::menus::cp;

pub fn menu() -> Vec<Node> {
    vec![cp("Polygonal Lasso Tool", "tool.select", json!({"tool": polygonal_lasso::ID}))]
}
