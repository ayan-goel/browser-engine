const video = document.getElementById("demo");
const list = document.getElementById("chapters");
const clock = (s) => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, "0")}`;

fetch("chapters.json").then((reply) => reply.json()).then((chapters) => {
  const buttons = chapters.map(({ at, name }) => {
    const button = document.createElement("button");
    const time = document.createElement("time");
    time.textContent = clock(at);
    button.append(time, name);
    button.addEventListener("click", () => {
      video.currentTime = at;
      video.play();
    });
    const row = document.createElement("li");
    row.append(button);
    list.append(row);
    return button;
  });
  const follow = () => {
    // Seeking lands a hair before the requested time in some browsers.
    const now = chapters.findLastIndex(({ at }) => at <= video.currentTime + 0.05);
    buttons.forEach((button, i) => button.toggleAttribute("aria-current", i === now));
  };
  video.addEventListener("timeupdate", follow);
  video.addEventListener("seeked", follow);
  follow();
});
