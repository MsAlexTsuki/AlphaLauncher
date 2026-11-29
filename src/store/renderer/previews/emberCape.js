export function createEmberCapeTexture() {
  const cape = document.createElement("canvas");
  cape.width = 64;
  cape.height = 32;

  const context = cape.getContext("2d");
  const gradient = context.createLinearGradient(0, 0, 64, 32);

  gradient.addColorStop(0, "#ffe0a0");
  gradient.addColorStop(0.5, "#d85a2c");
  gradient.addColorStop(1, "#54211c");

  context.fillStyle = gradient;
  context.fillRect(0, 0, 64, 32);

  context.globalAlpha = 0.28;
  context.fillStyle = "#ffb05b";

  for (let x = 0; x < 64; x += 8) {
    context.fillRect(x, 0, 2, 32);
  }

  context.globalAlpha = 1;
  context.fillStyle = "#61251e";
  context.fillRect(24, 8, 16, 16);

  context.fillStyle = "#ffc078";
  context.fillRect(28, 12, 8, 8);

  return cape;
}
