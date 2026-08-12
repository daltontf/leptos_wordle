use leptos::{prelude::*};
use leptos::ev::{MouseEvent, keydown};
use leptos_meta::{provide_meta_context, MetaTags, Stylesheet, Title};
use leptos_router::{
    components::{Route, Router, Routes},
    StaticSegment,
};
use web_sys::wasm_bindgen::JsCast;
use web_sys::HtmlButtonElement;

use std::collections::{HashSet, HashMap};
use std::sync::{Arc, Mutex};

use rand::prelude::*;

const SUCCESS_RESPONSES:[&str;6] = [
    "Luck?!",
    "Awesome!",
    "Good",
    "Average",
    "Meh",
    "Whew!"
 ];

lazy_static! {
    static ref LEGAL_GUESSES: HashSet<String> = String::from(include_str!("../resources/legal_guesses.txt")).lines()
        .chain(String::from(include_str!("../resources/target_words.txt")).lines())
        .map(|it| it.to_string()).collect();
}

lazy_static! {
    static ref TARGET_WORDS: Vec<String> = String::from(include_str!("../resources/target_words.txt")).lines()
        .map(|it| it.to_string()).collect();
}

#[derive(Clone, PartialEq, Copy)]
enum GuessState {
    NotEntered,
    Entered,
    NotInWord,
    InWord,
    Correct
}

#[derive(Clone)]
struct GuessLetter {
    letter: char,
    guessed: GuessState    
}

#[derive(Clone)]
struct AppState {
    word: [char; 5],
    words_state: [RwSignal<[GuessLetter;5]>;6],
    word_index: RwSignal<usize>,
    letter_index: RwSignal<usize>,
    message: RwSignal<String>,
    key_state_map: Arc<Mutex<HashMap<String, RwSignal<GuessState>>>>,
}

impl AppState {
    fn new(word: [char; 5]) -> Self {
        Self {
            word,
            words_state: std::array::from_fn(|_| Self::create_guess_word_signal()),
            word_index: RwSignal::<usize>::new(0),
            letter_index: RwSignal::<usize>::new(0),
            message: RwSignal::<String>::new(String::new()),
            key_state_map: Arc::new(Mutex::new(HashMap::<String, RwSignal<GuessState>>::new())),
        }
    }

    fn create_guess_word_signal() -> RwSignal<[GuessLetter;5]> {
        RwSignal::new([' '; 5].map(|letter| GuessLetter {
            letter,
            guessed: GuessState::NotEntered
        }))
    }

    fn handle_key(&self, key: String) -> bool {
        if key.len() == 1 {
            if let Some(c) = key.to_ascii_uppercase().chars().next() {
                if c.is_alphabetic() {
                    let wx = self.word_index.get();
                    let lx = self.letter_index.get();
                    let letters = self.words_state[wx].get();
                    let mut replace = letters;
                    replace[lx] = GuessLetter { 
                        letter: c, 
                        guessed: GuessState::Entered
                    };
                    self.words_state[wx].set(replace);
                    if lx < 4 {
                        self.letter_index.set(lx + 1);
                    }
                    return true;
                }            
            }
        } else {
            match key.as_str() {
                "Enter" => {
                    let lx = self.letter_index.get();
                    let wx = self.word_index.get();
                    let letters = self.words_state[wx].get();
                    if lx >= 4 && letters[4].letter != ' ' {  
                        if LEGAL_GUESSES.contains(&letters.iter().map(|l| l.letter).collect::<String>()) {
                            let mut replace = letters;
                            for (i, word_letter) in self.word.iter().enumerate() {
                                let guess_state: GuessState = if replace[i].letter == *word_letter { 
                                    GuessState::Correct
                                } else if self.word.contains(&replace[i].letter) {
                                    GuessState::InWord
                                } else {
                                    GuessState::NotInWord
                                };
                                replace[i] = GuessLetter { 
                                    letter: replace[i].letter, 
                                    guessed: guess_state
                                };
                                self.key_state_map.lock()
                                    .unwrap()
                                    .get_mut(&replace[i].letter.to_string())
                                    .iter().for_each(|signal| {
                                        if signal.get() != GuessState::Correct {
                                            signal.set(guess_state);
                                        }
                                    });
                            }
                            if replace.iter().all(|l| l.guessed == GuessState::Correct) {
                                self.message.set(String::from(SUCCESS_RESPONSES[wx]));
                            } else if wx == 5 {
                                self.message.set(format!("The word was {}", self.word.iter().collect::<String>()));
                            } else {
                                self.message.set(String::new());
                            }  
                                
                            self.words_state[wx].set(replace);
                            if wx < 5 {
                                self.word_index.set(wx + 1);
                                self.letter_index.set(0);
                            }                            
                        } else {
                            self.message.set(String::from("Not in word list"));
                        } 
                    }               
                    return true;
                },
                "\u{232B}" | "Backspace" => {
                    let wx = self.word_index.get();
                    let lx = self.letter_index.get();
                    let letters = self.words_state[wx].get();
                    let mut replace = letters;
                    replace[lx] = GuessLetter { 
                        letter: ' ', 
                        guessed: GuessState::NotEntered
                    };
                    self.words_state[wx].set(replace);
                    if lx > 0 {
                        self.letter_index.set(lx - 1);
                    }
                    return true;
                },
                _ => ()
            }
        }
        return false;
    }
}

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <AutoReload options=options.clone() />
                <HydrationScripts options/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_meta_context();

    view! {
        // injects a stylesheet into the document <head>
        // id=leptos means cargo-leptos will hot-reload this stylesheet
        <Stylesheet id="leptos" href="/pkg/leptos_kick.css"/>

        // sets the document title
        <Title text="Leptos Wordle"/>

        // content for this welcome page
        <Router>
            <main>
                <Routes fallback=|| "Page not found.".into_view()>
                    <Route path=StaticSegment("") view=HomePage/>
                </Routes>
            </main>
        </Router>
    }
}

#[component]
fn KeyboardKey(key: &'static str,
    key_state_map: Arc<Mutex<HashMap<String, RwSignal<GuessState>>>>,
    on_click: impl FnMut(MouseEvent) + 'static) -> impl IntoView {

    let guessed_state = *key_state_map.lock().unwrap().entry(key.to_string()).or_insert(RwSignal::new(GuessState::NotEntered));

    view! {
        <button class=move||format!("keyboard-key {}", class_for_guess_state(&guessed_state.get())) 
            data-key={key}
            on:click=on_click>{key}
        </button>
    }
}

#[component]
fn GuessWords(word: [char; 5]) -> impl IntoView {
    let app_state = AppState::new(word);

    let listener_app_state_clone = app_state.clone();
    
    window_event_listener(keydown, move |ev| {
        let key = ev.key();
        if listener_app_state_clone.handle_key(key) {
            ev.prevent_default();
        }
    });

    let on_click_app_state_clone = app_state.clone();
   
    let on_click = move |me:MouseEvent| {        
        let button = me
            .target()
            .unwrap()
            .dyn_into::<HtmlButtonElement>()
            .unwrap();
    
        if let Some(data_key) = button.get_attribute("data-key") {
            on_click_app_state_clone.handle_key(data_key);
        }
    };

    let view_key_state_clone = app_state.key_state_map.clone();

    view! {
        <div id="guess-words">
           <GuessWord state=app_state.words_state[0]/>
           <GuessWord state=app_state.words_state[1]/>
           <GuessWord state=app_state.words_state[2]/>
           <GuessWord state=app_state.words_state[3]/>
           <GuessWord state=app_state.words_state[4]/>
           <GuessWord state=app_state.words_state[5]/>
        </div>
        <div id="messages">{move|| app_state.message.get()}</div>
        <div id="keyboard">
            <div class="keyboard-row">
                {vec!["Q","W","E","R","T","Y","U","I","O","P"].iter().map(|key| {
                    view! { <KeyboardKey key=key key_state_map=view_key_state_clone.clone() on_click=on_click.clone()/> }
                }).collect_view()}
            </div>
            <div class="keyboard-row">
                {vec!["A","S","D","F","G","H","J","K","L"].iter().map(|key| {
                    view! { <KeyboardKey key=key key_state_map=view_key_state_clone.clone() on_click=on_click.clone()/> }
                }).collect_view()}
            </div>
            <div class="keyboard-row">
                {vec!["Enter","Z","X","C","V","B","N","M","L","\u{232B}"].iter().map(|key| {
                    view! { <KeyboardKey key=key key_state_map=view_key_state_clone.clone() on_click=on_click.clone()/> }
                }).collect_view()}
            </div>
        </div>
    }   
}

fn class_for_guess_state(guess: &GuessState) -> String {
    String::from(match guess {
        GuessState::NotEntered => "not-entered",
        GuessState::Entered => "entered",
        GuessState::NotInWord => "not-in-word",
        GuessState::InWord => "in-word",
        GuessState::Correct => "correct"      
    })
}

#[component]
fn GuessWord(state: RwSignal<[GuessLetter;5]>) -> impl IntoView {
    // Creates a reactive value to update the button
    view! {
        <div class="guess-word">
            {move|| state.get().iter()
                .map(|guess_letter| (guess_letter.guessed, guess_letter.letter))
                .map(|(guessed, letter)| 
                view! {
                    <div class=move||format!("guess-letter {}", class_for_guess_state(&guessed))>
                        { letter }
                    </div>
                })
                .collect_view()}
        </div>
    }   
}

#[component]
fn HomePage() -> impl IntoView {
    let random_word: [char; 5] = TARGET_WORDS.choose(&mut rand::thread_rng()).unwrap().as_str().chars()
        .collect::<Vec<char>>().try_into().unwrap();
    view! {
        <GuessWords word=random_word/>
    }
}