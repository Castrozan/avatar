(function (request) {
  const first = (selectors) =>
    selectors.map((selector) => document.querySelector(selector)).find(Boolean) || null;
  const textOf = (block, selector) => (block.querySelector(selector)?.textContent || "").trim();
  const captionRegion = () =>
    first(['div[aria-label="Legendas"]', 'div[aria-label="Captions"]']);
  const captions = (region) =>
    region
      ? Array.from(region.querySelectorAll(".nMcdL"))
          .map((block) => ({ speaker: textOf(block, ".NWpY1d"), text: textOf(block, ".ygicle") }))
          .filter((caption) => caption.text)
      : [];
  const inCall = () =>
    Boolean(first(['button[aria-label*="Sair da chamada"]', 'button[aria-label*="Leave call"]']));
  const muted = () =>
    Boolean(first(['button[aria-label="Ativar microfone"]', 'button[aria-label="Turn on microphone"]']));
  const presenter = () => {
    const pattern = /^(.*?)\s*(está apresentando|is presenting)/i;
    const leaves = Array.from(document.querySelectorAll("div, span")).filter(
      (element) => element.childElementCount === 0
    );
    const found = leaves.map((element) => (element.textContent || "").trim().match(pattern)).find(Boolean);
    return found ? found[1] || found[0] : null;
  };
  const sharedScreen = () =>
    Array.from(document.querySelectorAll("video"))
      .filter((video) => video.videoWidth > 600)
      .sort((left, right) => right.videoWidth * right.videoHeight - left.videoWidth * left.videoHeight)[0] || null;
  const draw = (video, width, height) => {
    const canvas = document.createElement("canvas");
    canvas.width = width;
    canvas.height = height;
    const context = canvas.getContext("2d", { willReadFrequently: true });
    context.drawImage(video, 0, 0, width, height);
    return { canvas, context };
  };
  const thumbnail = () => {
    const video = sharedScreen();
    if (!video) return null;
    const pixels = draw(video, 32, 18).context.getImageData(0, 0, 32, 18).data;
    const gray = [];
    for (let index = 0; index < pixels.length; index += 4) {
      gray.push(Math.round(0.299 * pixels[index] + 0.587 * pixels[index + 1] + 0.114 * pixels[index + 2]));
    }
    return gray;
  };
  const capture = () => {
    const video = sharedScreen();
    return video ? draw(video, video.videoWidth, video.videoHeight).canvas.toDataURL("image/jpeg", 0.85) : null;
  };
  const observe = () => {
    const region = captionRegion();
    const live = inCall();
    const presenting = presenter();
    return {
      in_call: live,
      muted: live ? muted() : null,
      captions_visible: Boolean(region),
      captions: captions(region),
      presenter: presenting,
      screen: presenting ? thumbnail() : null,
    };
  };
  return request === "capture" ? capture() : observe();
})
