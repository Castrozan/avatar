import contextlib

from .devtools import Page
from .reporting import CheckFailure, wait_for

ORIGIN = "https://meet.google.com"
LEAVE = "Sair da chamada|Leave call"
JOIN = "Participar agora|Join now"
CAMERA_OFF = "Desativar câmera|Turn off camera"
MICROPHONE_OFF = "Desativar microfone|Turn off microphone"
CAPTIONS_MENU = "Legendas e tradução|Captions and translation"
CAPTIONS_ON = "Ativar legendas|Turn on captions"
JOIN_HERE_TOO = "Participar por aqui também|Join here too"
DISMISS_NOTICE = "Entendi|Got it"
MICROPHONE_ON = "(^|\\s)Ativar microfone|(^|\\s)Turn on microphone"
OWN_CAPTION_NAMES = {"você", "you"}
CAPTION_SPEAKERS = "Array.from(document.querySelectorAll('[aria-label=\"Legendas\"] .NWpY1d, [aria-label=\"Captions\"] .NWpY1d')).map(element => element.innerText.trim())"
CAPTIONS_SHOWN = "document.querySelector('[aria-label=\"Legendas\"], [aria-label=\"Captions\"]') !== null"


class Call:
    def __init__(self, page):
        self.page = page
        self.left = False

    def in_call(self):
        return self.page.has_label(LEAVE)

    def language(self):
        return "pt" if self.page.evaluate("document.documentElement.lang").lower().startswith("pt") else "en"

    def address(self):
        return ORIGIN + self.page.evaluate("location.pathname")

    def microphone_live(self):
        return self.page.has_label(MICROPHONE_OFF)

    def captions_visible(self):
        return bool(self.page.evaluate(CAPTIONS_SHOWN))

    def caption_speakers(self):
        names = self.page.evaluate(CAPTION_SPEAKERS)
        return {name for name in names if name and name.lower() not in OWN_CAPTION_NAMES}

    def leave(self):
        with contextlib.suppress(Exception):
            self.page.activate()
            self.page.click_label_if_present(LEAVE)
            self.left = bool(wait_for(lambda: not self.in_call(), 15, interval=1.0))


def turn_captions_on(call):
    if not call.page.has_label(CAPTIONS_ON):
        call.page.click_label(CAPTIONS_MENU)
    call.page.click_label_if_present(CAPTIONS_ON)
    return wait_for(call.captions_visible, 8, interval=1.0)


def enable_captions(call):
    return any(turn_captions_on(call) for _ in range(3))


def join_silently(page):
    page.has_label(JOIN, timeout=60)
    page.click_label_if_present(CAMERA_OFF)
    page.click_label_if_present(MICROPHONE_OFF)

    def entered():
        if page.has_label(LEAVE):
            return True
        page.click_label_if_present(JOIN)
        return False

    if not wait_for(entered, 60, interval=3.0):
        raise CheckFailure(f"the host never entered the call; visible controls: {page.visible_labels()}")
    page.click_label_if_present(MICROPHONE_OFF)


@contextlib.contextmanager
def hosted_call(devtools):
    devtools.call("Browser.grantPermissions", {"origin": ORIGIN, "permissions": ["audioCapture"]})
    target = devtools.create_page(f"{ORIGIN}/new")
    call = Call(Page(devtools, target))
    try:
        join_silently(call.page)
        yield call
    finally:
        call.leave()
        devtools.close_page(target)


def join_here_too(page):
    page.has_label(JOIN_HERE_TOO, timeout=60)

    def entered():
        if page.has_label(LEAVE):
            return True
        if page.click_label_if_present(DISMISS_NOTICE):
            return False
        page.click_label_if_present(JOIN_HERE_TOO)
        return False

    if not wait_for(entered, 60, interval=3.0):
        raise CheckFailure(f"the second tab never joined the call; visible controls: {page.visible_labels()}")
    page.click_label_if_present(MICROPHONE_ON)


@contextlib.contextmanager
def second_tab_in_call(devtools, host):
    target = devtools.create_page(host.address())
    call = Call(Page(devtools, target))
    try:
        join_here_too(call.page)
        host.page.activate()
        yield call
    finally:
        call.leave()
        devtools.close_page(target)
