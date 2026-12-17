import base64
import json
import os
import socket
import struct
import urllib.parse

from .reporting import CheckFailure, wait_for

CONTINUATION, TEXT, CLOSE, PING, PONG = 0x0, 0x1, 0x8, 0x9, 0xA


class WebSocket:
    def __init__(self, url, timeout=60):
        parsed = urllib.parse.urlparse(url)
        self.socket = socket.create_connection((parsed.hostname, parsed.port), timeout=timeout)
        self.handshake(parsed)

    def handshake(self, parsed):
        key = base64.b64encode(os.urandom(16)).decode()
        request = (
            f"GET {parsed.path} HTTP/1.1\r\nHost: {parsed.netloc}\r\nUpgrade: websocket\r\n"
            f"Connection: Upgrade\r\nSec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n"
        )
        self.socket.sendall(request.encode())
        response = b""
        while not response.endswith(b"\r\n\r\n"):
            response += self.read(1)
        if b" 101 " not in response.split(b"\r\n")[0]:
            raise ConnectionError(response.decode(errors="replace"))

    def read(self, count):
        data = b""
        while len(data) < count:
            chunk = self.socket.recv(count - len(data))
            if not chunk:
                raise ConnectionError("DevTools closed the connection")
            data += chunk
        return data

    def send_frame(self, opcode, payload):
        header = bytes([0x80 | opcode])
        length = len(payload)
        if length < 126:
            header += bytes([0x80 | length])
        elif length < 65536:
            header += bytes([0x80 | 126]) + struct.pack(">H", length)
        else:
            header += bytes([0x80 | 127]) + struct.pack(">Q", length)
        mask = os.urandom(4)
        masked = bytes(byte ^ mask[index % 4] for index, byte in enumerate(payload))
        self.socket.sendall(header + mask + masked)

    def send(self, text):
        self.send_frame(TEXT, text.encode())

    def read_frame(self):
        first, second = self.read(2)
        length = second & 0x7F
        if length == 126:
            length = struct.unpack(">H", self.read(2))[0]
        elif length == 127:
            length = struct.unpack(">Q", self.read(8))[0]
        return first & 0x80, first & 0x0F, self.read(length)

    def receive(self):
        message = b""
        while True:
            final, opcode, payload = self.read_frame()
            if opcode == PING:
                self.send_frame(PONG, payload)
            elif opcode == CLOSE:
                raise ConnectionError("DevTools closed the connection")
            elif opcode in (TEXT, CONTINUATION):
                message += payload
                if final:
                    return message.decode()

    def close(self):
        self.socket.close()


class DevTools:
    def __init__(self, url, timeout=60):
        self.websocket = WebSocket(url, timeout)
        self.counter = 0

    def call(self, method, parameters=None, session=None):
        self.counter += 1
        message = {"id": self.counter, "method": method, "params": parameters or {}}
        if session:
            message["sessionId"] = session
        self.websocket.send(json.dumps(message))
        while True:
            reply = json.loads(self.websocket.receive())
            if reply.get("id") == self.counter:
                if "error" in reply:
                    raise RuntimeError(f"{method}: {reply['error']}")
                return reply["result"]

    def create_page(self, url, context=None):
        parameters = {"url": url} if context is None else {"url": url, "browserContextId": context}
        return self.call("Target.createTarget", parameters)["targetId"]

    def targets(self):
        return self.call("Target.getTargets")["targetInfos"]

    def close_page(self, target_id):
        self.call("Target.closeTarget", {"targetId": target_id})

    def close(self):
        self.websocket.close()


FIND = """(pattern) => { const expression = new RegExp(pattern, 'i');
 const candidates = Array.from(document.querySelectorAll('button, [role=button], input, [role=switch]'));
 const match = candidates.find(element => element.offsetParent !== null && expression.test((element.getAttribute('aria-label') || '') + ' ' + (element.innerText || '') + ' ' + (element.getAttribute('data-tooltip') || '')));
 if (!match) return null; const box = match.getBoundingClientRect(); return {x: box.x + box.width / 2, y: box.y + box.height / 2}; }"""
VISIBLE_LABELS = """Array.from(document.querySelectorAll('button, [role=button], input')).filter(element => element.offsetParent !== null).map(element => (element.getAttribute('aria-label') || element.innerText || '').trim().slice(0, 40)).filter(Boolean).slice(0, 25)"""


class Page:
    def __init__(self, devtools, target_id):
        self.devtools = devtools
        self.target_id = target_id
        self.session = None
        self.attach()

    def attach(self):
        self.session = self.devtools.call("Target.attachToTarget", {"targetId": self.target_id, "flatten": True})["sessionId"]

    def detach(self):
        self.devtools.call("Target.detachFromTarget", {"sessionId": self.session})
        self.session = None

    def activate(self):
        self.devtools.call("Target.activateTarget", {"targetId": self.target_id})

    def call(self, method, parameters=None):
        return self.devtools.call(method, parameters, self.session)

    def evaluate(self, expression):
        result = self.call("Runtime.evaluate", {"expression": expression, "returnByValue": True, "awaitPromise": True})
        if "exceptionDetails" in result:
            raise CheckFailure(str(result["exceptionDetails"])[:300])
        return result["result"].get("value")

    def click(self, x, y):
        for kind in ("mousePressed", "mouseReleased"):
            self.call("Input.dispatchMouseEvent", {"type": kind, "x": x, "y": y, "button": "left", "clickCount": 1})

    def position_of(self, pattern):
        return self.evaluate(f"({FIND})({json.dumps(pattern)})")

    def visible_labels(self):
        return self.evaluate(VISIBLE_LABELS)

    def has_label(self, pattern, timeout=0):
        return bool(wait_for(lambda: self.position_of(pattern), timeout, interval=1.0))

    def click_label(self, pattern, timeout=30):
        position = wait_for(lambda: self.position_of(pattern), timeout, interval=1.0)
        if not position:
            raise CheckFailure(f"nothing matching {pattern!r} appeared on {self.evaluate('location.href')}; visible controls: {self.visible_labels()}")
        self.click(position["x"], position["y"])

    def click_label_if_present(self, pattern):
        position = self.position_of(pattern)
        if position:
            self.click(position["x"], position["y"])
        return bool(position)

    def type_into(self, pattern, text):
        self.click_label(pattern)
        self.call("Input.insertText", {"text": text})
