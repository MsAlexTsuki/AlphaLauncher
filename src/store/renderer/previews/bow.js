import * as skinview3d from "skinview3d";

export function showBowPreview(viewer) {
  viewer.animation = new skinview3d.FunctionAnimation((model, progress) => {
    const cycle = (progress % 2.8) / 2.8;
    const ease = (value) => value * value * (3 - 2 * value);
    let bow = 0;
    if (cycle < 0.2) bow = ease(cycle / 0.2);
    else if (cycle < 0.62) bow = 1;
    else if (cycle < 0.82) bow = 1 - ease((cycle - 0.62) / 0.2);

    const angle = bow * 0.42;
    const cos = Math.cos(angle);
    const sin = Math.sin(angle);
    const body = model.skin.body;
    body.position.y = -12;
    body.innerLayer.position.y = 6;
    body.outerLayer.position.y = 6;
    body.rotation.x = angle;
    model.skin.head.position.y = -12 + 12 * cos;
    model.skin.head.position.z = 12 * sin;
    model.skin.head.rotation.x = -angle * 0.12;

    for (const arm of [model.skin.leftArm, model.skin.rightArm]) {
      arm.position.y = -12 + 10 * cos;
      arm.position.z = 10 * sin;
      arm.rotation.x = angle;
    }
  });
}