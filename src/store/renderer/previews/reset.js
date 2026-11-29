export function resetPreviewPose(player) {
  player.rotation.set(0, 0, 0);
  player.position.set(0, 0, 0);
  player.skin.resetJoints();
  player.skin.head.position.set(0, 0, 0);
  player.skin.body.position.set(0, -6, 0);
  player.skin.body.innerLayer.position.set(0, 0, 0);
  player.skin.body.outerLayer.position.set(0, 0, 0);
  player.skin.leftArm.position.set(5, -2, 0);
  player.skin.rightArm.position.set(-5, -2, 0);
}