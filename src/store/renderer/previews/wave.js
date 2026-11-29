import * as skinview3d from "skinview3d";

export function showWavePreview(viewer) {
  viewer.animation = new skinview3d.FunctionAnimation((model, progress) => {
    const wave = Math.sin(progress * 8.5);
    model.skin.rightArm.rotation.z = -2.15 + wave * 0.32;
    model.skin.rightArm.rotation.x = -0.15 + Math.sin(progress * 8.5 + 0.7) * 0.12;
    model.skin.head.rotation.y = 0;
    model.skin.body.rotation.y = 0;
  });
}