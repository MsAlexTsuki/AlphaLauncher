import * as skinview3d from "skinview3d";
import { makeFallbackSkin } from "./skin.js";

const USER_SKIN_URL = "https://minotar.net/skin/MsAlexTsuki";

function loadRemoteSkin(instance) {
  return new Promise((resolve) => {
    const image = new Image();
    image.crossOrigin = "anonymous";
    image.onload = () => {
      try {
        instance.loadSkin(image, { model: "auto-detect" });
        resolve(true);
      } catch (error) {
        console.warn("Alpha Store could not apply the account skin:", error);
        resolve(false);
      }
    };
    image.onerror = () => resolve(false);
    image.src = USER_SKIN_URL;
  });
}

export function createViewerManager(canvas) {
  let viewer = null;
  let viewerPromise = null;
  let resizeObserver = null;

  async function getViewer() {
    if (viewer) return viewer;
    if (viewerPromise) return viewerPromise;

    viewerPromise = (async () => {
      if (!canvas) throw new Error("3D preview canvas was not found.");
      const bounds = canvas.getBoundingClientRect();
      const width = Math.max(260, Math.round(bounds.width) || 320);
      const height = Math.max(320, Math.round(bounds.height) || 420);
      const instance = new skinview3d.SkinViewer({
        canvas, width, height, fov: 38, zoom: 0.82, background: 0x171a20
      });

      instance.controls.enablePan = false;
      instance.controls.enableZoom = false;
      instance.controls.enableDamping = true;
      instance.controls.rotateSpeed = 0.7;
      instance.globalLight.intensity = 2.4;
      instance.cameraLight.intensity = 0.55;
      instance.loadSkin(makeFallbackSkin(), { model: "default" });
      viewer = instance;

      const resize = () => {
        if (!viewer || !canvas.isConnected) return;
        const rect = canvas.getBoundingClientRect();
        if (rect.width > 0 && rect.height > 0) {
          viewer.setSize(Math.round(rect.width), Math.round(rect.height));
        }
      };

      if ("ResizeObserver" in window) {
        resizeObserver = new ResizeObserver(resize);
        resizeObserver.observe(canvas);
      } else {
        window.addEventListener("resize", resize);
      }
      resize();

      await loadRemoteSkin(instance);
      return instance;
    })().catch((error) => {
      viewerPromise = null;
      throw error;
    });

    return viewerPromise;
  }

  return { getViewer };
}