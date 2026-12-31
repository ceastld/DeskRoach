# 素材说明

蜘蛛、蚂蚁、苍蝇、卵囊和翻肚的蟑螂由 Rust 直接绘制。两张动图从离屏示例程序渲染的画面生成。

成虫背甲纹理由内置图像生成工具 image_gen 生成，启用透明背景。原图保存在 `assets/shell.png`。下方是完整提示词。

> Use case: photorealistic-natural. A single transparent PNG texture for a rigged insect model. A very realistic focus-stacked scientific macro photograph from DIRECTLY OVERHEAD of the central BODY ONLY of one live adult American cockroach (Periplaneta americana). Perfect flat dorsal view. Horizontal long axis, small head at the RIGHT, long closed wing tips at the LEFT. Isolate just the continuous sleek elongated oval body silhouette: the little black-brown head with two tiny black glossy eyes barely protruding at the right, the shield-like pronotum with its distinctive pale amber rim and dark oxblood mask markings, the subtly overlapping, elongated deep chestnut reddish brown leathery forewings tapering at the left, with intricate longitudinal venation, visible dark flanks. Folded wings cover the whole abdomen. It should look repulsively real, a freshly alive household pest, nuanced oily reflections along the hard shell, rich nearly-black shadow at edges, uneven micro-texture, subtle soft white specular glints. No stylization, no illustration, no 3D render. Very important: this is ONLY THE BODY LAYER of the model. All six legs and all antennae will be attached separately by an animator. OMIT legs, feet, feelers, antennae, protruding appendages, and tail completely. Completely intact clean body outline. No cast shadow, no floor, no background, no text. Fully transparent canvas. Center it with a small margin and fill the width of the landscape picture. Body is approximately 2.65 times longer than its width.

外形参考了 [Manaaki Whenua 的美洲大蠊图鉴](https://www.landcareresearch.co.nz/tools-and-resources/identification/what-is-this-bug/american-cockroach)。未把网页照片打包进程序。

`build.rs` 在编译时将纹理按透明度加权降采样。运行时程序根据尺寸挑选纹理级别，并按朝向计算高光和阴影。触角、尾须、口须、腿节、爪和胫节上的刺毛由 Rust 绘制。图标原稿为 `assets/icon.svg`，程序内嵌 `assets/roach.ico`。
