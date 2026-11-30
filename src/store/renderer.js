import { createViewerManager } from "./renderer/shared/viewer.js";
import { makeCapeTexture } from "./renderer/shared/skin.js";
import { resetPreviewPose } from "./renderer/previews/reset.js";
import { showWavePreview } from "./renderer/previews/wave.js";
import { showBowPreview } from "./renderer/previews/bow.js";
import { showGoldenSparkPreview } from "./renderer/previews/goldenSpark.js";
import { EMBER_CAPE_TEXTURE_URL } from "./renderer/previews/emberCape.js";

const AURORA_CAPE_TEXTURE_URL = "/store/assets/aurora-cape-hd-1024x512.png";
const canvas = document.getElementById("player-preview-canvas");
const label = document.querySelector(".player-preview-label");
const viewerManager = createViewerManager(canvas);

let activeItem = null;
let cleanupActivePreview = null;

function clearActivePreview() {
  if (cleanupActivePreview) {
    cleanupActivePreview();
    cleanupActivePreview = null;
  }
}

function applyPreview(item, instance) {
  clearActivePreview();
  instance.animation = null;
  resetPreviewPose(instance.playerObject);

  switch (item.id) {
    case "wave-emote":
      showWavePreview(instance);
      break;
    case "bow-emote":
      showBowPreview(instance);
      break;
    case "spark-effect":
      cleanupActivePreview = showGoldenSparkPreview(instance);
      break;
    default:
      // Capes, nameplates and standard cosmetics use the neutral player pose.
      break;
  }
}

async function show(item) {
  activeItem = item;
  const instance = await viewerManager.getViewer();
  if (activeItem !== item) return;

  if (item.category === "capes") {
    const capeTexture = item.id === "ember-cape"
      ? EMBER_CAPE_TEXTURE_URL
      : item.id === "aurora-cape"
        ? AURORA_CAPE_TEXTURE_URL
        : makeCapeTexture(item.id);
    instance.loadCape(capeTexture, { backEquipment: "cape" });
  } else {
    instance.loadCape(null);
  }

  // Every item starts from the same front-facing camera and neutral pose.
  instance.controls.reset();
  instance.resetCameraPose();
  instance.controls.update();

  applyPreview(item, instance);
  instance.render();

  label.textContent =
    item.id === "wave-emote" ? "WAVE EMOTE PREVIEW" :
    item.id === "bow-emote" ? "BOW EMOTE PREVIEW" :
    item.category === "capes" ? "CAPE PREVIEW" :
    item.category === "nametags" ? "NAMEPLATE PREVIEW" : "PLAYER PREVIEW";
}

window.AlphaStoreRenderer = { show };
window.dispatchEvent(new Event("alphastore-renderer-ready"));
