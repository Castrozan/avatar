import { Chess } from "chess.js";
import { GameLink } from "../game-link.js";

const AS_TEXT = "\uFE0E";
const GLYPHS = { k: "♚", q: "♛", r: "♜", b: "♝", n: "♞", p: "♟" };
const FILES = ["a", "b", "c", "d", "e", "f", "g", "h"];
const RANKS = [8, 7, 6, 5, 4, 3, 2, 1];
const SIDES = { w: "White", b: "Black" };
const SAVED_GAME = "chess-game";
const PLAY = "play_move";
const RESIGN = "resign";
const ACTIONS = [
  {
    name: PLAY,
    description: "Play one legal move, in standard notation such as Nf3 or exd5.",
    schema: {
      type: "object",
      properties: { move: { type: "string" } },
      required: ["move"],
    },
  },
  { name: RESIGN, description: "Give up this game." },
];

const element = (id) => document.getElementById(id);
const saved = JSON.parse(localStorage.getItem(SAVED_GAME) ?? "{}");
const chess = new Chess();
let person = saved.person ?? "w";
let chosen = null;
let resigned = null;
let moved = null;
if (saved.pgn) chess.loadPgn(saved.pgn);

const other = (side) => (side === "w" ? "b" : "w");
const over = () => resigned !== null || chess.isGameOver();
const agentToMove = () => !over() && chess.turn() === other(person);

const link = new GameLink({
  game: "Chess",
  actions: ACTIONS,
  onAction: actForAgent,
  onReady: resume,
  onStatus: (name) => {
    element("opponent-name").textContent = name ?? "Waiting for a player";
  },
});

function save() {
  const game = { pgn: chess.pgn(), person };
  localStorage.setItem(SAVED_GAME, JSON.stringify(game));
}

function ending() {
  if (resigned) return `${SIDES[resigned]} resigned`;
  if (chess.isCheckmate())
    return `Checkmate, ${SIDES[other(chess.turn())]} wins`;
  if (chess.isStalemate()) return "Draw by stalemate";
  if (chess.isThreefoldRepetition()) return "Draw by repetition";
  if (chess.isInsufficientMaterial()) return "Draw, too few pieces to win";
  return chess.isDraw() ? "Draw by the fifty-move rule" : null;
}

function positionForAgent() {
  const played = chess.history();
  const last = played.at(-1);
  return [
    last ? `Your opponent just played ${last}.` : "The game starts.",
    chess.inCheck() ? "You are in check." : "",
    `You are ${SIDES[other(person)]}. Position: ${chess.fen()}`,
    chess.ascii(),
    `Moves so far: ${played.join(" ") || "none"}`,
    `Legal moves: ${chess.moves().join(" ")}`,
  ]
    .filter(Boolean)
    .join("\n");
}

function askAgent() {
  link.ask("Play one move.", positionForAgent(), [PLAY, RESIGN]);
}

function resume() {
  link.tell(
    `A chess game against a person, who plays ${SIDES[person]}. Play to win, and enjoy it aloud.`,
  );
  if (agentToMove()) askAgent();
}

function afterMove() {
  save();
  draw();
  const result = ending();
  if (result) link.tell(`The game is over: ${result}.`, false);
  else if (agentToMove()) askAgent();
}

function actForAgent(name, { move }) {
  if (!agentToMove()) return { success: false, message: "It is not your turn." };
  if (name === RESIGN) {
    resigned = other(person);
    return { success: true, message: "You resigned.", after: afterMove };
  }
  try {
    moved = chess.move(move);
  } catch {
    const legal = chess.moves().join(" ");
    return { success: false, message: `${move} is not legal. Legal: ${legal}` };
  }
  return { success: true, message: moved.san, after: afterMove };
}

function targetsOf(square) {
  return chess.moves({ square, verbose: true }).map(({ to }) => to);
}

function choose(square) {
  if (over() || chess.turn() !== person) return;
  if (chosen && targetsOf(chosen).includes(square)) {
    moved = chess.move({ from: chosen, to: square, promotion: "q" });
    chosen = null;
    afterMove();
    return;
  }
  chosen = chess.get(square)?.color === person ? square : null;
  draw();
}

function slideFrom(node, { from, to }) {
  const direction = person === "w" ? 12.5 : -12.5;
  const columns = FILES.indexOf(from[0]) - FILES.indexOf(to[0]);
  const rows = Number(to[1]) - Number(from[1]);
  node.classList.add("moved");
  node.style.setProperty("--from-x", `${columns * direction}cqw`);
  node.style.setProperty("--from-y", `${rows * direction}cqw`);
}

function pieceNode(square, piece) {
  const node = document.createElement("span");
  node.className = `piece ${SIDES[piece.color].toLowerCase()}`;
  node.textContent = GLYPHS[piece.type] + AS_TEXT;
  if (moved?.to === square) slideFrom(node, moved);
  return node;
}

function marksOf(square, piece, targets) {
  const last = chess.history({ verbose: true }).at(-1);
  const target = targets.includes(square);
  return {
    dark: (FILES.indexOf(square[0]) + Number(square[1])) % 2 === 1,
    chosen: square === chosen,
    last: square === last?.from || square === last?.to,
    check:
      chess.inCheck() && piece?.type === "k" && piece.color === chess.turn(),
    target,
    taken: target && Boolean(piece),
  };
}

function squareNode(square, targets) {
  const piece = chess.get(square);
  const node = document.createElement("button");
  node.type = "button";
  node.className = "square";
  for (const [mark, on] of Object.entries(marksOf(square, piece, targets)))
    node.classList.toggle(mark, on);
  node.dataset.square = square;
  const label = piece ? `${square}, ${SIDES[piece.color]} ${piece.type}` : square;
  node.setAttribute("aria-label", label);
  if (piece) node.append(pieceNode(square, piece));
  node.onclick = () => choose(square);
  return node;
}

function squaresInView() {
  const squares = RANKS.flatMap((rank) => FILES.map((file) => file + rank));
  return person === "w" ? squares : squares.reverse();
}

function drawTurn() {
  const yours = !over() && chess.turn() === person;
  element("turn").classList.toggle("yours", yours);
  element("turn").textContent = ending() ?? (yours ? "Your move" : "Thinking");
}

function drawRecord() {
  const history = chess.history({ verbose: true });
  const taken = history.filter((it) => it.captured && it.color === person);
  element("taken").textContent = taken
    .map((it) => GLYPHS[it.captured] + AS_TEXT)
    .join("");
  element("moves").replaceChildren(
    ...history.map(({ san, color }, index) => {
      const item = document.createElement("li");
      item.textContent = color === "w" ? `${index / 2 + 1}. ${san}` : san;
      return item;
    }),
  );
  element("moves").scrollTop = element("moves").scrollHeight;
}

function draw() {
  const targets = chosen ? targetsOf(chosen) : [];
  element("board").replaceChildren(
    ...squaresInView().map((square) => squareNode(square, targets)),
  );
  drawRecord();
  drawTurn();
  moved = null;
}

function startOver(side) {
  person = side;
  resigned = null;
  chosen = null;
  chess.reset();
  save();
  draw();
  link.tell(`A new game starts. You play ${SIDES[other(person)]}.`);
  if (agentToMove()) askAgent();
}

function takeBack() {
  if (chess.turn() !== person || chess.history().length < 2) return;
  resigned = null;
  chess.undo();
  chess.undo();
  save();
  draw();
  link.tell("Your opponent took back the last move.");
}

element("restart").onclick = () => startOver(person);
element("switch").onclick = () => startOver(other(person));
element("undo").onclick = takeBack;
draw();
link.connect();
