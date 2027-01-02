const RECONNECT_MILLISECONDS = 1500;

export class GameLink {
  constructor({ game, actions, onAction, onReady, onStatus }) {
    this.game = game;
    this.actions = actions;
    this.onAction = onAction;
    this.onReady = onReady;
    this.onStatus = onStatus;
  }

  connect() {
    const port = new URLSearchParams(location.search).get("port") ?? "8000";
    this.socket = new WebSocket(`ws://127.0.0.1:${port}`);
    this.socket.onopen = () => this.begin();
    this.socket.onmessage = ({ data }) => this.receive(JSON.parse(data));
    this.socket.onclose = () => {
      this.onStatus(null);
      setTimeout(() => this.connect(), RECONNECT_MILLISECONDS);
    };
  }

  begin() {
    this.send("startup");
    this.send("actions/register", { actions: this.actions });
    this.onReady();
  }

  receive({ command, data }) {
    if (command === "startup") this.onStatus(data.session.displayName);
    if (command === "action") this.answer(data);
  }

  answer({ id, name, data }) {
    const { after, ...result } = this.outcomeOf(name, data);
    this.send("action/result", { id, ...result });
    after?.();
  }

  outcomeOf(name, data) {
    try {
      return this.onAction(name, data ? JSON.parse(data) : {});
    } catch (error) {
      return { success: false, message: error.message };
    }
  }

  send(command, data) {
    if (this.socket?.readyState !== WebSocket.OPEN) return;
    this.socket.send(JSON.stringify({ command, game: this.game, data }));
  }

  tell(message, silent = true) {
    this.send("context", { message, silent });
  }

  ask(query, state, names) {
    this.send("actions/force", { query, state, action_names: names });
  }
}
