import contextlib
import time

from .devtools import Page
from .reporting import CheckFailure, wait_for

ORIGIN = "https://meet.google.com"
LEAVE = "Sair da chamada|Leave call"
JOIN = "Participar agora|Join now"
ASK_TO_JOIN = "Ask to join|Pedir para participar"
CAMERA_OFF = "Desativar câmera|Turn off camera"
MICROPHONE_OFF = "Desativar microfone|Turn off microphone"
CAPTIONS_MENU = "Legendas e tradução|Captions and translation"
CAPTIONS_ON = "Ativar legendas|Turn on captions"
CAPTIONS_SHOWN = "document.querySelector('[aria-label=\"Legendas\"], [aria-label=\"Captions\"]') !== null"
WAITING_GUESTS = "convidado.*aguardando|guest.*waiting|waiting"
LOBBY_DIALOG = "Continue without microphone and camera|Continuar sem microfone e câmera"
REJECTED = "Return to home screen|Voltar para a tela inicial"
GUEST_ENTRY = "Continue as guest|Continuar como convidado"
NAME_FIELD = "Enter your name|Digite seu nome"
GUEST_MICROPHONE = "Microphone problem|Turn on microphone|Problema com o microfone"
GUEST_ATTEMPTS = 3
RETRY_PAUSE_SECONDS = 20
GUEST_NAME = "Marguerite Fixture"
JOIN_TIMEOUT_SECONDS = 90


class Call:
    def __init__(self, page, context=None):
        self.page = page
        self.context = context

    def in_call(self):
        return self.page.has_label(LEAVE)

    def language(self):
        return "pt" if self.page.evaluate("document.documentElement.lang").lower().startswith("pt") else "en"

    def address(self):
        return ORIGIN + self.page.evaluate("location.pathname")

    def rejected(self):
        return self.page.has_label(REJECTED)

    def microphone_live(self):
        return self.page.has_label(MICROPHONE_OFF)

    def captions_visible(self):
        return bool(self.page.evaluate(CAPTIONS_SHOWN))

    def leave(self):
        with contextlib.suppress(Exception):
            self.page.click_label_if_present(LEAVE)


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


def admit(host, guest_name):
    if host.page.click_label_if_present(f"Permitir {guest_name}|Admit {guest_name}"):
        return True
    host.page.click_label_if_present(WAITING_GUESTS)
    return False


def reach_name_field(page):
    def reached():
        if page.has_label(NAME_FIELD):
            return True
        page.click_label_if_present(LOBBY_DIALOG)
        page.click_label_if_present(GUEST_ENTRY)
        return False

    if not wait_for(reached, 60, interval=2.0):
        raise CheckFailure(f"the guest never reached the name field; visible controls: {page.visible_labels()}")


def enter_as_guest(page, guest_name):
    reach_name_field(page)
    page.type_into(NAME_FIELD, guest_name)
    page.click_label(ASK_TO_JOIN)


def admitted(host, guest, guest_name):
    def settled():
        admit(host, guest_name)
        return guest.in_call() or guest.rejected()

    wait_for(settled, JOIN_TIMEOUT_SECONDS, interval=2.0)
    return guest.in_call()


def knock(devtools, host, guest_name):
    context = devtools.call("Target.createBrowserContext", {"disposeOnDetach": True})["browserContextId"]
    guest = Call(Page(devtools, devtools.create_page(host.address(), context)), context)
    enter_as_guest(guest.page, guest_name)
    return guest, admitted(host, guest, guest_name)


def dispose(devtools, guest):
    guest.leave()
    devtools.call("Target.disposeBrowserContext", {"browserContextId": guest.context})


@contextlib.contextmanager
def guest_in_call(devtools, host, guest_name):
    for attempt in range(1, GUEST_ATTEMPTS + 1):
        guest, entered = knock(devtools, host, guest_name)
        if entered:
            break
        dispose(devtools, guest)
        time.sleep(RETRY_PAUSE_SECONDS)
    else:
        raise CheckFailure(f"the guest was refused {GUEST_ATTEMPTS} times by Google Meet")
    try:
        yield guest
    finally:
        dispose(devtools, guest)


def unmute_guest_microphone(devtools, guest):
    devtools.call("Browser.grantPermissions", {"origin": ORIGIN, "permissions": ["audioCapture"], "browserContextId": guest.context})
    guest.page.click_label(GUEST_MICROPHONE)
