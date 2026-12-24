use crate::fakes::{RecordingCharacter, addressee, directory_holding};
use avatar_floor::addressee::current;
use avatar_floor::floor::{ServantCharacter, give_the_room_to, show_the_holder};
use std::error::Error;
use std::io;
use std::path::Path;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::{Scope, ScopedJoinHandle};
use std::time::Duration;

const LONG_ENOUGH_TO_OVERTAKE: Duration = Duration::from_millis(200);

#[derive(Default)]
struct Screen {
    shown: Mutex<String>,
}

impl ServantCharacter for Screen {
    fn show_for(&self, servant: &str) {
        if let Ok(mut shown) = self.shown.lock() {
            servant.clone_into(&mut shown);
        }
    }
}

struct SlowScreen<'a> {
    screen: &'a Screen,
    switching: Sender<()>,
    overtaken: Receiver<()>,
}

impl ServantCharacter for SlowScreen<'_> {
    fn show_for(&self, servant: &str) {
        let _ = self.switching.send(());
        let _ = self.overtaken.recv_timeout(LONG_ENOUGH_TO_OVERTAKE);
        self.screen.show_for(servant);
    }
}

fn hand_to_the_third_during_the_switch<'scope>(
    scope: &'scope Scope<'scope, '_>,
    directory: &'scope Path,
    screen: &'scope Screen,
    (started, finished): (Receiver<()>, Sender<()>),
) -> ScopedJoinHandle<'scope, io::Result<()>> {
    scope.spawn(move || {
        let _ = started.recv();
        let handed = give_the_room_to(directory, &addressee("p3", "third", 0, None), screen);
        let _ = finished.send(());
        handed
    })
}

fn shown_after_overlapping_handovers(directory: &Path) -> io::Result<String> {
    let screen = Screen::default();
    let (switching, started) = channel();
    let (finished, overtaken) = channel();
    let slow = SlowScreen {
        screen: &screen,
        switching,
        overtaken,
    };
    std::thread::scope(|scope| {
        let channels = (started, finished);
        let third = hand_to_the_third_during_the_switch(scope, directory, &screen, channels);
        give_the_room_to(directory, &addressee("p2", "second", 0, None), &slow)?;
        third.join().map_err(|_| io::Error::other("panicked"))?
    })?;
    let shown = screen
        .shown
        .lock()
        .map_err(|_| io::Error::other("poisoned"))?;
    Ok(shown.clone())
}

#[test]
fn overlapping_handovers_end_on_the_holders_character() -> Result<(), Box<dyn Error>> {
    let directory = directory_holding(Some(&addressee("p1", "first", 0, None)))?;
    let shown = shown_after_overlapping_handovers(directory.path())?;
    let holder = current(directory.path())?.map(|held| held.servant);
    assert_eq!(holder.as_deref(), Some("third"));
    assert_eq!(shown, "third");
    Ok(())
}

#[test]
fn a_speaker_who_lost_the_room_shows_its_new_holder() -> Result<(), Box<dyn Error>> {
    let directory = directory_holding(Some(&addressee("p2", "second", 0, None)))?;
    let character = RecordingCharacter::default();
    show_the_holder(directory.path(), "first", &character)?;
    assert_eq!(character.shown(), vec!["second".to_owned()]);
    Ok(())
}

#[test]
fn a_speaker_in_an_empty_room_shows_itself() -> Result<(), Box<dyn Error>> {
    let directory = directory_holding(None)?;
    let character = RecordingCharacter::default();
    show_the_holder(directory.path(), "first", &character)?;
    assert_eq!(character.shown(), vec!["first".to_owned()]);
    Ok(())
}
