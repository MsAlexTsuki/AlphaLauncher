import * as skinview3d from "skinview3d";
import * as THREE from "three";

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

function createTrail(player) {
  const texture = createSparkTexture();
  const particles = [];
  for (let index = 0; index < 52; index += 1) {
    const material = new THREE.SpriteMaterial({
      map: texture, color: 0xffd36a, transparent: true, opacity: 0,
      blending: THREE.AdditiveBlending, depthWrite: false, toneMapped: false
    });
    const sprite = new THREE.Sprite(material);
    sprite.visible = false;
    sprite.renderOrder = 3;
    player.add(sprite);
    particles.push({
      sprite, material, age: 1, lifetime: 0, originX: 0, originY: 0,
      driftX: 0, driftY: 0, size: 0, depth: 0
    });
  }
  return { player, texture, particles, nextParticle: 0, spawnTimer: 0, lastProgress: 0 };
}

function spawnParticle(trail, gait) {
  const particle = trail.particles[trail.nextParticle];
  trail.nextParticle = (trail.nextParticle + 1) % trail.particles.length;
  particle.age = 0;
  particle.lifetime = 0.78 + Math.random() * 0.42;
  particle.originX = (Math.random() - 0.5) * 1.35 + Math.sin(gait * 0.5) * 0.18;
  // Keep the preview trail below the soles of the player model.
  particle.originY = -17.5 + (Math.random() - 0.5) * 0.3;
  particle.driftX = (Math.random() - 0.5) * 1.2;
  particle.driftY = (Math.random() - 0.5) * 1.0;
  particle.size = 0.9 + Math.random() * 0.85;
  particle.depth = 1.5 + Math.random() * 1.2;
  particle.sprite.position.set(particle.originX, particle.originY, -particle.depth);
  particle.sprite.scale.setScalar(particle.size);
  particle.sprite.visible = true;
}

export function showGoldenSparkPreview(viewer) {
  const player = viewer.playerObject;
  const trail = createTrail(player);
  const walking = new skinview3d.WalkingAnimation();
  walking.headBobbing = false;
  walking.addAnimation((_model, progress) => {
    const delta = Math.max(0, Math.min(0.1, progress - trail.lastProgress));
    trail.lastProgress = progress;
    trail.spawnTimer += delta;
    const gait = progress * 8;
    while (trail.spawnTimer >= 0.032) {
      trail.spawnTimer -= 0.032;
      spawnParticle(trail, gait);
    }
    for (const particle of trail.particles) {
      if (particle.age >= particle.lifetime) continue;
      particle.age += delta;
      const life = Math.min(1, particle.age / particle.lifetime);
      const fade = Math.min(1, particle.age / 0.045) * Math.max(0, 1 - Math.pow(life, 1.45));
      particle.sprite.position.set(
        particle.originX + particle.driftX * life + Math.sin(gait + particle.age * 5) * 0.12,
        particle.originY + particle.driftY * life,
        -(particle.depth + life * 15)
      );
      particle.sprite.scale.setScalar(particle.size * (1.15 - life * 0.25));
      particle.material.opacity = fade;
      if (life >= 1) particle.sprite.visible = false;
    }
  });
  viewer.animation = walking;
  return () => {
    for (const particle of trail.particles) {
      player.remove(particle.sprite);
      particle.material.dispose();
    }
    trail.texture.dispose();
  };
}