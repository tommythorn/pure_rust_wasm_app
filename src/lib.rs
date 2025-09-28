use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use web_sys::{Document, Element, HtmlInputElement};

// Import the `console.log` function from the browser
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

// Define a macro for easier console logging
macro_rules! console_log {
    ($($t:tt)*) => (log(&format_args!($($t)*).to_string()))
}

#[wasm_bindgen]
pub struct App {
    document: Document,
    root: Element,
    counter: i32,
    todos: Vec<String>,
}

// Thread-local storage for the app instance (WASM is single-threaded anyway)
thread_local! {
    static APP_INSTANCE: RefCell<Option<Rc<RefCell<App>>>> = const { RefCell::new(None) };
}

#[wasm_bindgen]
impl App {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Result<App, JsValue> {
        console_error_panic_hook::set_once();

        let window = web_sys::window().ok_or("No global window")?;
        let document = window.document().ok_or("No document")?;
        let root = document.get_element_by_id("app").ok_or("No #app element")?;

        let app = App {
            document,
            root,
            counter: 0,
            todos: Vec::new(),
        };

        console_log!("App initialized successfully");
        Ok(app)
    }

    pub fn start(&mut self) -> Result<(), JsValue> {
        console_log!("Starting app...");
        self.render()?;
        self.setup_event_delegation()?;
        console_log!("App started successfully");
        Ok(())
    }

    fn render(&self) -> Result<(), JsValue> {
        console_log!("Rendering app...");

        // Clear existing content
        self.root.set_inner_html("");

        // Create and inject CSS
        self.inject_styles()?;

        // Create app structure
        let container = self.create_element("div", Some("container"))?;

        // Header
        let header = self.create_element("h1", None)?;
        header.set_text_content(Some("Pure Rust WASM App"));
        container.append_child(&header)?;

        // Counter section
        let counter_section = self.create_counter_section()?;
        container.append_child(&counter_section)?;

        // Todo section
        let todo_section = self.create_todo_section()?;
        container.append_child(&todo_section)?;

        // API section
        let api_section = self.create_api_section()?;
        container.append_child(&api_section)?;

        self.root.append_child(&container)?;
        console_log!("Render complete");
        Ok(())
    }

    fn inject_styles(&self) -> Result<(), JsValue> {
        let head = self.document.head().ok_or("No head element")?;

        // Remove existing styles by querying the document instead
        let existing_styles = self
            .document
            .query_selector_all("style[data-rust-app='true']")?;
        for i in 0..existing_styles.length() {
            if let Some(style) = existing_styles.get(i)
                && let Some(parent) = style.parent_node() {
                    parent.remove_child(&style)?;
                }
        }

        let style = self.document.create_element("style")?;
        style.set_attribute("data-rust-app", "true")?;
        style.set_text_content(Some(
            r#"
            body {
                font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
                line-height: 1.6;
                max-width: 800px;
                margin: 0 auto;
                padding: 20px;
                background: #f5f5f5;
            }
            .container {
                background: white;
                padding: 30px;
                border-radius: 10px;
                box-shadow: 0 2px 10px rgba(0,0,0,0.1);
            }
            .section {
                margin: 30px 0;
                padding: 20px;
                border: 1px solid #ddd;
                border-radius: 5px;
                background: #fafafa;
            }
            .debug {
                background: #e8f4fd;
                border-left: 4px solid #007acc;
                padding: 10px;
                margin: 10px 0;
                font-family: monospace;
                font-size: 12px;
            }
            button {
                background: #007acc;
                color: white;
                border: none;
                padding: 8px 16px;
                border-radius: 4px;
                cursor: pointer;
                margin: 5px;
                font-size: 14px;
                transition: background-color 0.2s;
            }
            button:hover { background: #005a9e; }
            button:disabled { background: #ccc; cursor: not-allowed; }
            button.danger { background: #dc3545; }
            button.danger:hover { background: #c82333; }
            input {
                padding: 8px;
                border: 1px solid #ddd;
                border-radius: 4px;
                margin: 5px;
                font-size: 14px;
            }
            .counter { 
                font-size: 2em; 
                text-align: center; 
                margin: 20px 0; 
                color: #007acc;
                font-weight: bold;
            }
            .todo-item { 
                padding: 15px; 
                margin: 8px 0; 
                background: white; 
                border: 1px solid #e0e0e0;
                border-radius: 6px;
                display: flex;
                justify-content: space-between;
                align-items: center;
                transition: box-shadow 0.2s;
            }
            .todo-item:hover {
                box-shadow: 0 2px 8px rgba(0,0,0,0.1);
            }
            .todo-text {
                flex-grow: 1;
                margin-right: 10px;
            }
            .api-result {
                background: #f8f9fa;
                padding: 15px;
                border-radius: 4px;
                margin: 10px 0;
                white-space: pre-wrap;
                font-family: monospace;
                border: 1px solid #e9ecef;
                max-height: 200px;
                overflow-y: auto;
            }
            .input-group {
                display: flex;
                gap: 10px;
                margin: 15px 0;
            }
            .input-group input {
                flex-grow: 1;
                margin: 0;
            }
            .empty-state {
                text-align: center;
                color: #666;
                font-style: italic;
                padding: 20px;
            }
        "#,
        ));

        head.append_child(&style)?;
        Ok(())
    }

    // Event delegation instead of individual listeners
    fn setup_event_delegation(&self) -> Result<(), JsValue> {
        console_log!("Setting up event delegation...");

        let document = &self.document;
        let body = document.body().ok_or("No body element")?;

        // Use event delegation on document body
        let closure = Closure::wrap(Box::new(|event: web_sys::Event| {
            if let Some(target) = event.target()
                && let Ok(element) = target.dyn_into::<Element>() {
                    let tag_name = element.tag_name().to_lowercase();

                    if tag_name == "button" {
                        let id = element.id();
                        console_log!("Button clicked: {}", id);

                        APP_INSTANCE.with(|app_cell| {
                            if let Some(app_ref) = app_cell.borrow().as_ref() {
                                let mut app = app_ref.borrow_mut();
                                match id.as_str() {
                                    "increment-btn" => app.increment(),
                                    "decrement-btn" => app.decrement(),
                                    "reset-btn" => app.reset(),
                                    "add-todo-btn" => app.handle_add_todo(),
                                    "fetch-btn" => app.handle_fetch_data(),
                                    id if id.starts_with("delete-") => {
                                        if let Ok(index) = id[7..].parse::<usize>() {
                                            app.remove_todo(index);
                                        }
                                    }
                                    _ => console_log!("Unhandled button: {}", id),
                                }
                            }
                        });
                    } else if tag_name == "input" && element.id() == "todo-input" {
                        // Handle Enter key in todo input
                        if let Ok(keyboard_event) = event.dyn_into::<web_sys::KeyboardEvent>()
                            && keyboard_event.key() == "Enter" {
                                APP_INSTANCE.with(|app_cell| {
                                    if let Some(app_ref) = app_cell.borrow().as_ref() {
                                        app_ref.borrow_mut().handle_add_todo();
                                    }
                                });
                            }
                    }
                }
        }) as Box<dyn FnMut(_)>);

        body.add_event_listener_with_callback("click", closure.as_ref().unchecked_ref())?;
        body.add_event_listener_with_callback("keypress", closure.as_ref().unchecked_ref())?;
        closure.forget(); // Keep the closure alive

        console_log!("Event delegation setup complete");
        Ok(())
    }

    fn create_element(&self, tag: &str, class: Option<&str>) -> Result<Element, JsValue> {
        let element = self.document.create_element(tag)?;
        if let Some(class_name) = class {
            element.set_class_name(class_name);
        }
        Ok(element)
    }

    fn create_counter_section(&self) -> Result<Element, JsValue> {
        let section = self.create_element("div", Some("section"))?;

        let title = self.create_element("h2", None)?;
        title.set_text_content(Some("Interactive Counter"));
        section.append_child(&title)?;

        // Debug info
        let debug = self.create_element("div", Some("debug"))?;
        debug.set_text_content(Some(&format!("Debug: Counter value = {}", self.counter)));
        section.append_child(&debug)?;

        let counter_display = self.create_element("div", Some("counter"))?;
        counter_display.set_text_content(Some(&format!("Count: {}", self.counter)));
        counter_display.set_id("counter-display");
        section.append_child(&counter_display)?;

        let button_container = self.create_element("div", None)?;

        let inc_btn = self.create_button("➕ Increment", "increment-btn")?;
        let dec_btn = self.create_button("➖ Decrement", "decrement-btn")?;
        let reset_btn = self.create_button("🔄 Reset", "reset-btn")?;

        button_container.append_child(&inc_btn)?;
        button_container.append_child(&dec_btn)?;
        button_container.append_child(&reset_btn)?;
        section.append_child(&button_container)?;

        Ok(section)
    }

    fn create_todo_section(&self) -> Result<Element, JsValue> {
        let section = self.create_element("div", Some("section"))?;

        let title = self.create_element("h2", None)?;
        title.set_text_content(Some("Todo List"));
        section.append_child(&title)?;

        // Debug info
        let debug = self.create_element("div", Some("debug"))?;
        debug.set_text_content(Some(&format!("Debug: {} todos in list", self.todos.len())));
        section.append_child(&debug)?;

        let input_container = self.create_element("div", Some("input-group"))?;
        let todo_input = self
            .document
            .create_element("input")?
            .dyn_into::<HtmlInputElement>()?;
        todo_input.set_id("todo-input");
        todo_input.set_placeholder("Add a todo item... (press Enter or click Add)");

        let add_btn = self.create_button("➕ Add Todo", "add-todo-btn")?;

        input_container.append_child(&todo_input)?;
        input_container.append_child(&add_btn)?;
        section.append_child(&input_container)?;

        let todo_list = self.create_element("div", None)?;
        todo_list.set_id("todo-list");

        if self.todos.is_empty() {
            let empty_state = self.create_element("div", Some("empty-state"))?;
            empty_state.set_text_content(Some("No todos yet. Add one above!"));
            todo_list.append_child(&empty_state)?;
        } else {
            for (index, todo) in self.todos.iter().enumerate() {
                let todo_item = self.create_todo_item(todo, index)?;
                todo_list.append_child(&todo_item)?;
            }
        }

        section.append_child(&todo_list)?;
        Ok(section)
    }

    fn create_api_section(&self) -> Result<Element, JsValue> {
        let section = self.create_element("div", Some("section"))?;

        let title = self.create_element("h2", None)?;
        title.set_text_content(Some("API Demo"));
        section.append_child(&title)?;

        let description = self.create_element("p", None)?;
        description.set_text_content(Some("Click the button below to simulate an API call:"));
        section.append_child(&description)?;

        let fetch_btn = self.create_button("🌐 Fetch Data", "fetch-btn")?;
        section.append_child(&fetch_btn)?;

        let result_div = self.create_element("div", Some("api-result"))?;
        result_div.set_id("api-result");
        result_div.set_text_content(Some("Click 'Fetch Data' to see a simulated API response"));
        section.append_child(&result_div)?;

        Ok(section)
    }

    fn create_button(&self, text: &str, id: &str) -> Result<Element, JsValue> {
        let button = self.document.create_element("button")?;
        button.set_text_content(Some(text));
        button.set_id(id);

        // Add danger class for delete buttons
        if id.starts_with("delete-") {
            button.set_class_name("danger");
        }

        Ok(button)
    }

    fn create_todo_item(&self, todo: &str, index: usize) -> Result<Element, JsValue> {
        let item = self.create_element("div", Some("todo-item"))?;

        let text = self.create_element("div", Some("todo-text"))?;
        text.set_text_content(Some(&format!("{}. {}", index + 1, todo)));

        let delete_btn = self.create_button("🗑️ Delete", &format!("delete-{}", index))?;

        item.append_child(&text)?;
        item.append_child(&delete_btn)?;

        Ok(item)
    }

    pub fn increment(&mut self) {
        console_log!(
            "Incrementing counter from {} to {}",
            self.counter,
            self.counter + 1
        );
        self.counter += 1;
        self.update_counter_display();
    }

    pub fn decrement(&mut self) {
        console_log!(
            "Decrementing counter from {} to {}",
            self.counter,
            self.counter - 1
        );
        self.counter -= 1;
        self.update_counter_display();
    }

    pub fn reset(&mut self) {
        console_log!("Resetting counter from {} to 0", self.counter);
        self.counter = 0;
        self.update_counter_display();
    }

    pub fn handle_add_todo(&mut self) {
        console_log!("Handling add todo...");
        if let Some(input) = self.document.get_element_by_id("todo-input") {
            let input = input.dyn_into::<HtmlInputElement>().unwrap();
            let value = input.value().trim().to_string();
            if !value.is_empty() {
                console_log!("Adding todo: '{}'", value);
                self.todos.push(value);
                input.set_value("");

                // Re-render the entire app to update todo list
                if let Err(e) = self.render() {
                    console_log!("Error re-rendering after adding todo: {:?}", e);
                }
            } else {
                console_log!("Empty todo input, not adding");
            }
        } else {
            console_log!("Could not find todo-input element");
        }
    }

    pub fn remove_todo(&mut self, index: usize) {
        console_log!("Removing todo at index {}", index);
        if index < self.todos.len() {
            let removed = self.todos.remove(index);
            console_log!("Removed todo: '{}'", removed);

            // Re-render the entire app to update todo list
            if let Err(e) = self.render() {
                console_log!("Error re-rendering after removing todo: {:?}", e);
            }
        } else {
            console_log!("Invalid todo index: {}", index);
        }
    }

    pub fn handle_fetch_data(&self) {
        console_log!("Handling fetch data...");
        let result_div = self.document.get_element_by_id("api-result").unwrap();
        result_div.set_text_content(Some("🔄 Loading data..."));

        // Clone necessary data for the async closure
        let document = self.document.clone();

        wasm_bindgen_futures::spawn_local(async move {
            console_log!("Starting async fetch simulation...");

            // Simulate API call with setTimeout via Promise
            let promise = js_sys::Promise::new(&mut |resolve, _reject| {
                let window = web_sys::window().unwrap();
                let resolve_clone = resolve.clone();

                let closure = Closure::once_into_js(move || {
                    let data = serde_json::json!({
                        "status": "success",
                        "message": "Hello from simulated API!",
                        "timestamp": js_sys::Date::now(),
                        "random_number": js_sys::Math::random(),
                        "user_agent": web_sys::window().unwrap().navigator().user_agent().unwrap_or_default(),
                        "todos_count": 0, // We don't have access to app state here
                        "counter_value": 0 // We don't have access to app state here
                    });

                    let result = JsValue::from_str(&serde_json::to_string_pretty(&data).unwrap());
                    resolve_clone.call1(&JsValue::NULL, &result).unwrap();
                });

                window
                    .set_timeout_with_callback_and_timeout_and_arguments_0(
                        closure.as_ref().unchecked_ref(),
                        1500, // 1.5 second delay
                    )
                    .unwrap();
            });

            match wasm_bindgen_futures::JsFuture::from(promise).await {
                Ok(data) => {
                    let response = data
                        .as_string()
                        .unwrap_or_else(|| "Invalid response".to_string());
                    console_log!("API simulation complete: {}", response);

                    if let Some(result_div) = document.get_element_by_id("api-result") {
                        result_div
                            .set_text_content(Some(&format!("✅ API Response:\n{}", response)));
                    }
                }
                Err(e) => {
                    console_log!("API simulation error: {:?}", e);
                    if let Some(result_div) = document.get_element_by_id("api-result") {
                        result_div.set_text_content(Some(&format!("❌ Error: {:?}", e)));
                    }
                }
            }
        });
    }

    fn update_counter_display(&self) {
        if let Some(display) = self.document.get_element_by_id("counter-display") {
            display.set_text_content(Some(&format!("Count: {}", self.counter)));
            console_log!("Counter display updated to: {}", self.counter);
        } else {
            console_log!("Warning: counter-display element not found");
        }
    }
}

// Initialize the app
#[wasm_bindgen(start)]
pub fn main() {
    console_log!("🦀 Pure Rust WASM app initializing...");

    match App::new() {
        Ok(mut app) => {
            if let Err(e) = app.start() {
                console_log!("❌ Failed to start app: {:?}", e);
                return;
            }

            // Store app instance in thread-local storage
            let app_rc = Rc::new(RefCell::new(app));
            APP_INSTANCE.with(|app_cell| {
                *app_cell.borrow_mut() = Some(app_rc);
            });

            console_log!("✅ App initialized successfully!");
        }
        Err(e) => {
            console_log!("❌ Failed to create app: {:?}", e);
        }
    }
}
