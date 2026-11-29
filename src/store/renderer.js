import * as skinview3d from "skinview3d";
import * as THREE from "three";

const canvas = document.getElementById("player-preview-canvas");
const preview = document.getElementById("modal-art");
const label = document.querySelector(".player-preview-label");
const USER_SKIN_URL = "https://minotar.net/skin/MsAlexTsuki";

let viewer = null;
let viewerPromise = null;
let resizeObserver = null;
let activeItem = null;
let sparkTrailLayers = [];
let sparkTrailOwner = null;

function makeFallbackSkin() {
  const skin = document.createElement("canvas");
  skin.width = 64;
  skin.height = 64;
  const ctx = skin.getContext("2d");
  const rect = (x, y, w, h, color) => {
    ctx.fillStyle = color;
    ctx.fillRect(x, y, w, h);
  };

  // A complete classic 64x64 Minecraft skin texture. The 3D renderer
  // supplies the actual head, torso, arm and leg geometry.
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

function makeCapeTexture(itemId) {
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

async function createViewer() {
  if (viewer) return viewer;
  if (viewerPromise) return viewerPromise;

  viewerPromise = (async () => {
    if (!canvas) throw new Error("3D preview canvas was not found.");
    const bounds = canvas.getBoundingClientRect();
    const width = Math.max(260, Math.round(bounds.width) || 320);
    const height = Math.max(320, Math.round(bounds.height) || 420);

    const instance = new skinview3d.SkinViewer({
      canvas,
      width,
      height,
      fov: 38,
      zoom: 0.82,
      background: 0x171a20
    });

    instance.controls.enablePan = false;
    instance.controls.enableZoom = false;
    instance.controls.enableDamping = true;
    instance.controls.rotateSpeed = 0.7;
    instance.globalLight.intensity = 2.4;
    instance.cameraLight.intensity = 0.55;

    // Always put a valid Minecraft skin on the model first. The remote
    // account skin replaces this fallback only after it has loaded.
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

function createSparkTrail(player) {
  const segments = 32;
  const strands = [
    { width: 0.78, color: 0xffa51f, opacity: 0.13, phase: 0, offset: 0 },
    { width: 0.36, color: 0xffc247, opacity: 0.3, phase: 0.12, offset: 0 },
    { width: 0.105, color: 0xfff0b5, opacity: 0.9, phase: 0.08, offset: 0 },
    { width: 0.075, color: 0xffc247, opacity: 0.58, phase: 1.35, offset: -0.42 },
    { width: 0.075, color: 0xffc247, opacity: 0.58, phase: -1.35, offset: 0.42 }
  ];

  return strands.map((strand) => {
    const geometry = new THREE.BufferGeometry();
    const positions = new Float32Array((segments + 1) * 2 * 3);
    const indices = [];

    for (let index = 0; index < segments; index += 1) {
      const first = index * 2;
      const next = first + 2;
      indices.push(first, first + 1, next, first + 1, next + 1, next);
    }

    geometry.setAttribute("position", new THREE.BufferAttribute(positions, 3));
    geometry.setIndex(indices);

    const material = new THREE.MeshBasicMaterial({
      color: strand.color,
      transparent: true,
      opacity: strand.opacity,
      blending: THREE.AdditiveBlending,
      depthWrite: false,
      side: THREE.DoubleSide,
      toneMapped: false
    });
    const ribbon = new THREE.Mesh(geometry, material);
    ribbon.frustumCulled = false;
    ribbon.renderOrder = 2;
    player.add(ribbon);

    return { geometry, material, ribbon, positions, segments, ...strand };
  });
}

function animateSparkTrail(walking, strands) {
  walking.addAnimation((model, progress) => {
    const gait = progress * 8;

    for (const strand of strands) {
      for (let index = 0; index <= strand.segments; index += 1) {
        const along = index / strand.segments;
        const fade = Math.pow(1 - along, 0.82);
        const wave = gait * 0.58 + along * 7.2 + strand.phase;
        const centerX =
          strand.offset +
          Math.sin(wave) * (0.16 + along * 0.48) +
          Math.sin(wave * 0.63) * 0.12;
        const centerY =
          -7.1 +
          Math.sin(gait * 0.72 + along * 8.4 + strand.phase) * (0.2 + along * 0.18) -
          along * 0.35;
        const centerZ = -1.7 - along * 8.2;
        const width = strand.width * fade * (0.82 + Math.sin(wave * 1.4) * 0.18);
        const sideX = Math.cos(wave * 0.35) * width;
        const sideY = Math.sin(wave * 0.35) * width * 0.22;
        const offset = index * 6;

        strand.positions[offset] = centerX - sideX;
        strand.positions[offset + 1] = centerY - sideY;
        strand.positions[offset + 2] = centerZ;
        strand.positions[offset + 3] = centerX + sideX;
        strand.positions[offset + 4] = centerY + sideY;
        strand.positions[offset + 5] = centerZ;
      }

      strand.geometry.attributes.position.needsUpdate = true;
    }
  });
}

function clearSparkTrail() {
  if (sparkTrailOwner) {
    for (const strand of sparkTrailLayers) {
      sparkTrailOwner.remove(strand.ribbon);
      strand.geometry.dispose();
      strand.material.dispose();
    }
  }
  sparkTrailLayers = [];
  sparkTrailOwner = null;
}


function applyPose(item) {
  if (!viewer) return;
  clearSparkTrail();
  viewer.animation = null;
  const player = viewer.playerObject;
  player.rotation.set(0, 0, 0);
  player.position.set(0, 0, 0);
  player.skin.resetJoints();
  player.skin.body.innerLayer.position.y = 0;
  player.skin.body.outerLayer.position.y = 0;

  if (item.id === "wave-emote") {
    viewer.animation = new skinview3d.FunctionAnimation((model, progress) => {
      const wave = Math.sin(progress * 8.5);
      model.skin.rightArm.rotation.z = -2.15 + wave * 0.32;
      model.skin.rightArm.rotation.x = -0.15 + Math.sin(progress * 8.5 + 0.7) * 0.12;
      model.skin.head.rotation.y = 0;
      model.skin.body.rotation.y = 0;
    });
  } else if (item.id === "bow-emote") {
    viewer.animation = new skinview3d.FunctionAnimation((model, progress) => {
      const cycle = (progress % 2.8) / 2.8;
      const ease = (value) => value * value * (3 - 2 * value);
      let bow = 0;

      if (cycle < 0.2) {
        bow = ease(cycle / 0.2);
      } else if (cycle < 0.62) {
        bow = 1;
      } else if (cycle < 0.82) {
        bow = 1 - ease((cycle - 0.62) / 0.2);
      }

      const angle = bow * 0.42;
      const cos = Math.cos(angle);
      const sin = Math.sin(angle);

      // skinview3d places the torso pivot at its shoulders by default.
      // Move the pivot to the waist so the torso stays attached to the legs.
      const body = model.skin.body;
      body.position.y = -12;
      body.innerLayer.position.y = 6;
      body.outerLayer.position.y = 6;
      body.rotation.x = angle;

      // Keep the head and shoulder joints attached to the rotating torso.
      model.skin.head.position.y = -12 + 12 * cos;
      model.skin.head.position.z = 12 * sin;
      model.skin.head.rotation.x = -angle * 0.12;

      for (const arm of [model.skin.leftArm, model.skin.rightArm]) {
        arm.position.y = -12 + 10 * cos;
        arm.position.z = 10 * sin;
        arm.rotation.x = angle;
      }
    });
  } else if (item.id === "spark-effect") {
    // Keep the player facing the camera and place the trail behind them on the negative Z axis.
    // The ribbons sit around the lower legs, not below the model.
    sparkTrailOwner = player;
    sparkTrailLayers = createSparkTrail(player);

    const walking = new skinview3d.WalkingAnimation();
    walking.headBobbing = false;
    animateSparkTrail(walking, sparkTrailLayers);
    viewer.animation = walking;
  }
}

async function show(item) {
  activeItem = item;
  label.textContent = item.category === "capes" ? "CAPE PREVIEW" : "PLAYER PREVIEW";
  const instance = await createViewer();
  if (activeItem !== item) return;

  if (item.category === "capes") {
    instance.loadCape(makeCapeTexture(item.id), { backEquipment: "cape" });
  } else {
    instance.loadCape(null);
  }

  applyPose(item);
  instance.controls.update();
  instance.render();
  label.textContent =
    item.id === "wave-emote" ? "WAVE EMOTE PREVIEW" :
    item.id === "bow-emote" ? "BOW EMOTE PREVIEW" :
    item.category === "capes" ? "CAPE PREVIEW" :
    item.category === "nametags" ? "NAMEPLATE PREVIEW" : "PLAYER PREVIEW";
}

window.AlphaStoreRenderer = { show };
window.dispatchEvent(new Event("alphastore-renderer-ready"));
