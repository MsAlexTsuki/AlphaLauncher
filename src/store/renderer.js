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

function createSparkTexture() {
  const textureCanvas = document.createElement("canvas");
  textureCanvas.width = 64;
  textureCanvas.height = 64;
  const context = textureCanvas.getContext("2d");

  const glow = context.createRadialGradient(32, 32, 0, 32, 32, 31);
  glow.addColorStop(0, "rgba(255, 255, 235, 1)");
  glow.addColorStop(0.1, "rgba(255, 232, 150, 1)");
  glow.addColorStop(0.28, "rgba(255, 190, 55, 0.92)");
  glow.addColorStop(0.58, "rgba(255, 151, 20, 0.38)");
  glow.addColorStop(1, "rgba(255, 130, 0, 0)");
  context.fillStyle = glow;
  context.fillRect(0, 0, 64, 64);

  context.save();
  context.translate(32, 32);
  context.globalCompositeOperation = "lighter";
  context.fillStyle = "rgba(255, 255, 225, 1)";
  context.shadowColor = "rgba(255, 190, 45, 1)";
  context.shadowBlur = 13;
  context.beginPath();
  context.moveTo(0, -25);
  context.quadraticCurveTo(4, -5, 25, 0);
  context.quadraticCurveTo(4, 5, 0, 25);
  context.quadraticCurveTo(-4, 5, -25, 0);
  context.quadraticCurveTo(-4, -5, 0, -25);
  context.fill();
  context.restore();

  const texture = new THREE.CanvasTexture(textureCanvas);
  texture.needsUpdate = true;
  return texture;
}

function createSparkTrail(player) {
  const texture = createSparkTexture();
  const particles = [];
  const particleCount = 52;

  for (let index = 0; index < particleCount; index += 1) {
    const material = new THREE.SpriteMaterial({
      map: texture,
      color: 0xffd36a,
      transparent: true,
      opacity: 0,
      blending: THREE.AdditiveBlending,
      depthWrite: false,
      toneMapped: false
    });
    const sprite = new THREE.Sprite(material);
    sprite.visible = false;
    sprite.renderOrder = 3;
    player.add(sprite);
    particles.push({
      sprite,
      material,
      age: 1,
      lifetime: 0,
      originX: 0,
      originY: 0,
      driftX: 0,
      driftY: 0,
      size: 0,
      depth: 0
    });
  }

  return { player, texture, particles, nextParticle: 0, spawnTimer: 0, lastProgress: 0 };
}

function spawnSparkParticle(trail, gait) {
  const particle = trail.particles[trail.nextParticle];
  trail.nextParticle = (trail.nextParticle + 1) % trail.particles.length;

  particle.age = 0;
  particle.lifetime = 0.78 + Math.random() * 0.42;
  particle.originX = (Math.random() - 0.5) * 1.35 + Math.sin(gait * 0.5) * 0.18;
  // The player model's feet end at Y=-16; spawn the trail below the soles.
  particle.originY = -17.5 + (Math.random() - 0.5) * 0.3;
  particle.driftX = (Math.random() - 0.5) * 1.2;
  particle.driftY = (Math.random() - 0.5) * 1.0;
  particle.size = 0.9 + Math.random() * 0.85;
  particle.depth = 1.5 + Math.random() * 1.2;

  particle.sprite.position.set(particle.originX, particle.originY, -particle.depth);
  particle.sprite.scale.setScalar(particle.size);
  particle.sprite.visible = true;
}

function animateSparkTrail(walking, trail) {
  walking.addAnimation((model, progress) => {
    const delta = Math.max(0, Math.min(0.1, progress - trail.lastProgress));
    trail.lastProgress = progress;
    trail.spawnTimer += delta;

    const gait = progress * 8;
    while (trail.spawnTimer >= 0.032) {
      trail.spawnTimer -= 0.032;
      spawnSparkParticle(trail, gait);
    }

    for (const particle of trail.particles) {
      if (particle.age >= particle.lifetime) continue;

      particle.age += delta;
      const life = Math.min(1, particle.age / particle.lifetime);
      const fadeIn = Math.min(1, particle.age / 0.045);
      const fadeOut = Math.max(0, 1 - Math.pow(life, 1.45));
      const fade = fadeIn * fadeOut;
      const travel = life;

      particle.sprite.position.set(
        particle.originX + particle.driftX * travel + Math.sin(gait + particle.age * 5) * 0.12,
        particle.originY + particle.driftY * travel,
        -(particle.depth + travel * 15)
      );
      particle.sprite.scale.setScalar(particle.size * (1.15 - life * 0.25));
      particle.material.opacity = fade * 1;
      if (life >= 1) particle.sprite.visible = false;
    }
  });
}

function clearSparkTrail() {
  if (sparkTrailOwner) {
    for (const particle of sparkTrailLayers.particles) {
      sparkTrailOwner.remove(particle.sprite);
      particle.material.dispose();
    }
    sparkTrailLayers.texture.dispose();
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

  // Restore every joint position as well as its rotation. resetJoints()
  // does not reset the head's Z position after the bow animation moves it.
  player.skin.head.position.set(0, 0, 0);
  player.skin.body.position.set(0, -6, 0);
  player.skin.body.innerLayer.position.set(0, 0, 0);
  player.skin.body.outerLayer.position.set(0, 0, 0);
  player.skin.leftArm.position.set(5, -2, 0);
  player.skin.rightArm.position.set(-5, -2, 0);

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
    // Render the walking trail as textured particle sprites behind the player.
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

  // Reset the camera and orbit controls whenever a new preview is selected.
  instance.controls.reset();
  instance.resetCameraPose();
  instance.controls.update();

  applyPose(item);
  instance.render();
  label.textContent =
    item.id === "wave-emote" ? "WAVE EMOTE PREVIEW" :
    item.id === "bow-emote" ? "BOW EMOTE PREVIEW" :
    item.category === "capes" ? "CAPE PREVIEW" :
    item.category === "nametags" ? "NAMEPLATE PREVIEW" : "PLAYER PREVIEW";
}

window.AlphaStoreRenderer = { show };
window.dispatchEvent(new Event("alphastore-renderer-ready"));
