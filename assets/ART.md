# 素材说明

蚂蚁、苍蝇、卵囊和翻肚的蟑螂由 Rust 直接绘制。两张动图从离屏示例程序渲染的画面生成。

## 狼蛛

透明纹理 `assets/wolf.png` 由内置图像生成工具 image_gen 生成。程序分别在头胸部、腹部、触肢和足节上采样纹理颜色。八条步足各有自己的落点，按髋部和踝部的位置求出关节高度，分别投影。小尺寸下先以更高分辨率绘制，再按预乘透明度缩小，减少细腿走动时的闪烁。

> Create a single transparent photographic asset of ONE small, slender, real European brown field wolf spider (Trochosa ruricola) for a scientific digital specimen collection. Perfectly vertical, DIRECTLY overhead dorsal macro photograph, sensor plane exactly parallel to the ground, long body axis perfectly HORIZONTAL with face pointing to the RIGHT (3 o'clock) and the rear of the abdomen to the LEFT (9 o'clock). Entire spider including ALL EIGHT delicate long walking legs in frame, four above the body and four below, all legs individually separated, resting on an invisible flat plane in a normal alert splayed walking stance. Spread limbs like a real field wolf spider. No two legs overlap. Fine, slightly translucent ochre-brown jointed legs with irregular smoky dark flecks, patches, thin scraggly bristles, slender tips. Do not draw a fat tarantula. The abdomen is egg-shaped, slightly longer than the cephalothorax, gray umber with complex subtle natural mottled hairs and faint chevron flecks. Cephalothorax dark walnut with a straw-brown longitudinal central band, tiny dark bead eyes at front, two little short pedipalps in front. Incredibly realistic earthy muted coloration. No stylization, no exaggerated geometry or patterns. A real slightly asymmetric living wild spider, detailed natural history focus-stacked photography, extremely fine individual hairs, tiny contact darkening inside leg joints, broad soft skylight from top, all parts perfectly in focus. No scene, no background, NO cast shadow, no outline, no objects, no text, no labels, no colored matte. True transparent alpha cutout. Square composition with tight margins around all eight feet.

## 相对大小

用大型美洲大蠊作为参照，每毫米约对应 1.8 个逻辑像素。选择的是有代表性的成体体长，旨在呈现大小差异。屏幕上的物理尺寸仍取决于显示器和缩放设置。

| 体长参考 | 动画基准体长（逻辑像素） |
| --- | ---: |
| [佛罗里达大学 · 美洲大蠊](https://edis.ifas.ufl.edu/publication/IN298/pdf) | 72 |
| [欧洲蜘蛛图鉴 · Trochosa ruricola](https://araneae.nmbe.ch/data/1089/Trochosa_ruricola) | 22 |
| [佛罗里达大学 · 家蝇](https://entnemdept.ufl.edu/projex/gallery/dl/Beneficial_Arthropods_Parasitoids/TEXT/DIP_House_fly_Musca_domestica.html) | 12 |
| [苏塞克斯野生动物信托 · 黑园蚁工蚁](https://sussexwildlifetrust.org.uk/articles/species-of-the-day-black-garden-ant/) | 8 |

## 美洲大蠊

成虫背甲纹理由内置图像生成工具 image_gen 生成，启用透明背景。原图保存在 `assets/shell.png`。下方是完整提示词。

> Use case: photorealistic-natural. A single transparent PNG texture for a rigged insect model. A very realistic focus-stacked scientific macro photograph from DIRECTLY OVERHEAD of the central BODY ONLY of one live adult American cockroach (Periplaneta americana). Perfect flat dorsal view. Horizontal long axis, small head at the RIGHT, long closed wing tips at the LEFT. Isolate just the continuous sleek elongated oval body silhouette: the little black-brown head with two tiny black glossy eyes barely protruding at the right, the shield-like pronotum with its distinctive pale amber rim and dark oxblood mask markings, the subtly overlapping, elongated deep chestnut reddish brown leathery forewings tapering at the left, with intricate longitudinal venation, visible dark flanks. Folded wings cover the whole abdomen. It should look repulsively real, a freshly alive household pest, nuanced oily reflections along the hard shell, rich nearly-black shadow at edges, uneven micro-texture, subtle soft white specular glints. No stylization, no illustration, no 3D render. Very important: this is ONLY THE BODY LAYER of the model. All six legs and all antennae will be attached separately by an animator. OMIT legs, feet, feelers, antennae, protruding appendages, and tail completely. Completely intact clean body outline. No cast shadow, no floor, no background, no text. Fully transparent canvas. Center it with a small margin and fill the width of the landscape picture. Body is approximately 2.65 times longer than its width.

外形参考了 [Manaaki Whenua 的美洲大蠊图鉴](https://www.landcareresearch.co.nz/tools-and-resources/identification/what-is-this-bug/american-cockroach)。未把网页照片打包进程序。

`build.rs` 在编译时将纹理按透明度加权降采样。运行时程序根据尺寸挑选纹理级别，并按朝向计算高光和阴影。触角、尾须、口须、腿节、爪和胫节上的刺毛由 Rust 绘制。图标原稿为 `assets/icon.svg`，程序内嵌 `assets/roach.ico`。
