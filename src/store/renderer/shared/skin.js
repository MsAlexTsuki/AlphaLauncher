export function makeFallbackSkin() {
  const skin = document.createElement("canvas");
  skin.width = 64;
  skin.height = 64;
  const ctx = skin.getContext("2d");
  const rect = (x, y, w, h, color) => {
    ctx.fillStyle = color;
    ctx.fillRect(x, y, w, h);
  };

  rect(0, 0, 64, 64, "#76533d");
  rect(8, 0, 8, 8, "#493126");
  rect(16, 0, 8, 8, "#493126");
  rect(0, 8, 8, 8, "#493126");
  rect(8, 8, 8, 8, "#e4b58d");
  rect(16, 8, 8, 8, "#e4b58d");
  rect(24, 8, 8, 8, "#493126");
  rect(10, 11, 2, 2, "#29252a");
  rect(18, 11, 2, 2, "#29252a");
  rect(13, 14, 4, 1, "#9d5e51");
  rect(20, 16, 8, 4, "#293d50");
  rect(16, 20, 4, 12, "#293d50");
  rect(20, 20, 8, 12, "#35536b");
  rect(28, 20, 4, 12, "#243649");
  rect(32, 20, 8, 12, "#293d50");
  rect(20, 32, 8, 4, "#243649");
  rect(44, 16, 4, 4, "#e4b58d");
  rect(40, 20, 4, 12, "#e4b58d");
  rect(44, 20, 4, 12, "#d5a17e");
  rect(48, 20, 4, 12, "#b98268");
  rect(52, 20, 4, 12, "#e4b58d");
  rect(4, 16, 4, 4, "#293d50");
  rect(0, 20, 4, 12, "#293d50");
  rect(4, 20, 4, 12, "#35536b");
  rect(8, 20, 4, 12, "#243649");
  rect(12, 20, 4, 12, "#293d50");
  rect(4, 32, 4, 4, "#26313c");
  rect(0, 36, 4, 12, "#26313c");
  rect(4, 36, 4, 12, "#354657");
  rect(8, 36, 4, 12, "#26313c");
  rect(4, 48, 4, 4, "#202a34");
  rect(20, 48, 4, 4, "#26313c");
  rect(16, 52, 4, 12, "#26313c");
  rect(20, 52, 4, 12, "#354657");
  rect(24, 52, 4, 12, "#26313c");
  rect(20, 60, 4, 4, "#202a34");
  return skin;
}

export function makeCapeTexture(itemId) {
  const cape = document.createElement("canvas");
  cape.width = 64;
  cape.height = 32;
  const ctx = cape.getContext("2d");
  const ember = itemId === "ember-cape";
  const gradient = ctx.createLinearGradient(0, 0, 64, 32);
  gradient.addColorStop(0, ember ? "#ffe0a0" : "#fff0b0");
  gradient.addColorStop(0.5, ember ? "#d85a2c" : "#d7a43c");
  gradient.addColorStop(1, ember ? "#54211c" : "#6d4a19");
  ctx.fillStyle = gradient;
  ctx.fillRect(0, 0, 64, 32);
  ctx.globalAlpha = 0.28;
  ctx.fillStyle = ember ? "#ffb05b" : "#fff0b0";
  for (let x = 0; x < 64; x += 8) ctx.fillRect(x, 0, 2, 32);
  ctx.globalAlpha = 1;
  ctx.fillStyle = ember ? "#61251e" : "#755019";
  ctx.fillRect(24, 8, 16, 16);
  ctx.fillStyle = ember ? "#ffc078" : "#ffe7a0";
  ctx.fillRect(28, 12, 8, 8);
  return cape;
}