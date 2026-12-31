# 素材说明

四种成体使用独立的微距风格纹理。卵囊、翻肚的蟑螂和蛛网由 Rust 直接绘制。演示动图取自程序离屏渲染的画面。

## 蛛网

每一张网都按本次选定的角落生成。蜘蛛的移动和丝线的延伸共用一条路径，细丝在打结后形成弧线。鼠标掠过网心时，固定在屏幕边上的锚点保持不动，越靠近中心的丝线颤动越明显。这是为桌面动画设计的织网行为。

## 黑园蚁

透明纹理 `assets/ant.png` 由内置工具 image_gen 单独生成。程序以颈部和细腰为转轴，分别计算头部、胸部和腹部的朝向与反光。六条腿交替支撑身体，两根触角从头部的触角窝伸出，扫动频率略有差别。

> A genuine-looking scientific natural history photomicrograph, transparent RGBA PNG, of exactly ONE small black garden ant worker, Lasius niger. Camera directly above, perfectly orthogonal dorsal view down onto the entire top surface of its back. Long landscape format, ant's body fills the width with narrow clear margins, horizontal centerline straight left to right. Tail / gaster at the LEFT (9 o'clock), FACE AT THE RIGHT (3 o'clock). For a jointed animation rig, photograph ONLY the intact CENTRAL BODY of the ant in one piece. NO legs and NO antennae whatsoever, these will be rigged separately by the animator. Keep the tiny brown interlocking jaw tips, flat small side compound eyes and two faint antenna sockets. Tightly frame the central body alone. Natural slender worker proportions: softly tapered and segmented egg-shaped large black gaster with the faintest smoky amber edges of overlapping tergites, attached by one very narrow pinched waist with a dark raised petiole node to the slender subtly bronze-black uneven sculpted thorax, short neck then a compact rounded-square dark walnut head with fine mouthparts. Very dark espresso-black overall, subtle warm dark brown on thorax, realistic scattered pale sensory micro hairs and faint dust, subtle pebbled exoskeleton surface, very fine cuticle striations and soft irregular highlights. It should look like an actual tiny household ant in a field guide photographed with a focus-stacked microscope, all details in focus, soft large diffused overhead lighting, slight asymmetry. No cartoon, no shiny plastic, no 3D model, no bright red, no extra parts or detached pieces. No legs, wings, antennae or visible limb stumps. True transparent background with clean alpha edge; no white outline, no cast shadow, no surface beneath, no label, no scale bar.

## 家蝇

透明纹理 `assets/fly.png` 由内置工具 image_gen 单独生成。纹理只包含躯干和头部。胸背的短毛、腹部斑纹和复眼随关节转动。前足抬起时从复眼上方擦过，飞行时足部收起。翅膜、翅脉、翅根的小鳞瓣和振翅模糊由 Rust 实时绘制。

> Use case: photorealistic-natural. Produce a transparent, clean-edged photographic texture of just ONE adult female common house fly (Musca domestica), strictly vertical camera, perfectly flat dorsal view from directly overhead. Landscape orientation, fly centered along a horizontal line across canvas, abdomen LEFT at 9 o'clock, head RIGHT at 3 o'clock. Photograph just the connected CENTRAL BODY for a 3D animation rig. All legs and wings are separate independent rigged elements and must be OMITTED. Only the natural insect silhouette from the rounded tapered end of the abdomen through the thorax to the front of the head. NO legs, NO wings, NO limb fragments, NO large antennae, NO additional objects. Keep two VERY short pale black aristate sensory buds at the mouth, natural tiny coarse irregular spiny bristles and micro hairs. A real wild ordinary gray housefly. Compact oval gray-brown abdomen has translucent tawny beige patches at the sides, a dark broken central stripe and subtle checkered overlapping tergites. Robust dusty silver-gray velvety thorax with FOUR distinct dark longitudinal charcoal stripes running horizontally in image, with raised scutellum and sparse black backward pointing bristles. A relatively short wide head at the right, twin close-set deep muted garnet red curved compound eyes, tiny detailed ommatidia, a narrow dull silver dark central frons between them. Eyes are organically integrated into the head, NOT bright cherry red balls. Anatomical proportions natural, abdomen 43 percent, thorax 35 percent and head 22 percent of body length; width approximately 40 percent of total length. Perfect scientific focus stacked macro photography, true realistic natural texture, diffused skylight from above, subtle highlights, all parts sharply resolved. Horizontal, not diagonal. Fill most of the width but leave small clear margin around all of it. Alpha transparent PNG isolated cutout. No background, no shadow, no text, no ground, no cartoon, no illustration, no shiny plastic, no 3D render.

## 狼蛛

透明纹理 `assets/wolf.png` 由内置图像生成工具 image_gen 生成。程序分别在头胸部、腹部、触肢和足节上采样纹理颜色。八条步足各有自己的落点，按髋部和踝部的位置求出关节高度，分别投影。小尺寸下先以更高分辨率绘制，再按预乘透明度缩小，减少细腿走动时的闪烁。

> Create a single transparent photographic asset of ONE small, slender, real European brown field wolf spider (Trochosa ruricola) for a scientific digital specimen collection. Perfectly vertical, DIRECTLY overhead dorsal macro photograph, sensor plane exactly parallel to the ground, long body axis perfectly HORIZONTAL with face pointing to the RIGHT (3 o'clock) and the rear of the abdomen to the LEFT (9 o'clock). Entire spider including ALL EIGHT delicate long walking legs in frame, four above the body and four below, all legs individually separated, resting on an invisible flat plane in a normal alert splayed walking stance. Spread limbs like a real field wolf spider. No two legs overlap. Fine, slightly translucent ochre-brown jointed legs with irregular smoky dark flecks, patches, thin scraggly bristles, slender tips. Do not draw a fat tarantula. The abdomen is egg-shaped, slightly longer than the cephalothorax, gray umber with complex subtle natural mottled hairs and faint chevron flecks. Cephalothorax dark walnut with a straw-brown longitudinal central band, tiny dark bead eyes at front, two little short pedipalps in front. Incredibly realistic earthy muted coloration. No stylization, no exaggerated geometry or patterns. A real slightly asymmetric living wild spider, detailed natural history focus-stacked photography, extremely fine individual hairs, tiny contact darkening inside leg joints, broad soft skylight from top, all parts perfectly in focus. No scene, no background, NO cast shadow, no outline, no objects, no text, no labels, no colored matte. True transparent alpha cutout. Square composition with tight margins around all eight feet.

## 相对大小

用大型美洲大蠊作为参照，每毫米约对应 1.8 个逻辑像素。为方便在桌面上看清苍蝇，绘制时将其体长从 12 个逻辑像素调至 14 个。大型蜘蛛的出现频率是动画设定。屏幕上的物理尺寸仍取决于显示器和缩放设置。

| 体长参考 | 动画基准体长（逻辑像素） |
| --- | ---: |
| [佛罗里达大学 · 美洲大蠊](https://edis.ifas.ufl.edu/publication/IN298/pdf) | 72 |
| [欧洲蜘蛛图鉴 · Trochosa ruricola](https://araneae.nmbe.ch/data/1089/Trochosa_ruricola) | 22，少数为 31–34 |
| [佛罗里达大学 · 家蝇](https://entnemdept.ufl.edu/projex/gallery/dl/Beneficial_Arthropods_Parasitoids/TEXT/DIP_House_fly_Musca_domestica.html) | 14 |
| [苏塞克斯野生动物信托 · 黑园蚁工蚁](https://sussexwildlifetrust.org.uk/articles/species-of-the-day-black-garden-ant/) | 8 |

## 美洲大蠊

成虫背甲纹理由内置图像生成工具 image_gen 生成，启用透明背景。原图保存在 `assets/shell.png`。下方是完整提示词。

> Use case: photorealistic-natural. A single transparent PNG texture for a rigged insect model. A very realistic focus-stacked scientific macro photograph from DIRECTLY OVERHEAD of the central BODY ONLY of one live adult American cockroach (Periplaneta americana). Perfect flat dorsal view. Horizontal long axis, small head at the RIGHT, long closed wing tips at the LEFT. Isolate just the continuous sleek elongated oval body silhouette: the little black-brown head with two tiny black glossy eyes barely protruding at the right, the shield-like pronotum with its distinctive pale amber rim and dark oxblood mask markings, the subtly overlapping, elongated deep chestnut reddish brown leathery forewings tapering at the left, with intricate longitudinal venation, visible dark flanks. Folded wings cover the whole abdomen. It should look repulsively real, a freshly alive household pest, nuanced oily reflections along the hard shell, rich nearly-black shadow at edges, uneven micro-texture, subtle soft white specular glints. No stylization, no illustration, no 3D render. Very important: this is ONLY THE BODY LAYER of the model. All six legs and all antennae will be attached separately by an animator. OMIT legs, feet, feelers, antennae, protruding appendages, and tail completely. Completely intact clean body outline. No cast shadow, no floor, no background, no text. Fully transparent canvas. Center it with a small margin and fill the width of the landscape picture. Body is approximately 2.65 times longer than its width.

外形参考了 [Manaaki Whenua 的美洲大蠊图鉴](https://www.landcareresearch.co.nz/tools-and-resources/identification/what-is-this-bug/american-cockroach)。未把网页照片打包进程序。

`build.rs` 在编译时将纹理按透明度加权降采样。运行时程序根据尺寸挑选纹理级别，并按朝向计算高光和阴影。触角、尾须、口须、腿节、爪和胫节上的刺毛由 Rust 绘制。图标原稿为 `assets/icon.svg`，程序内嵌 `assets/roach.ico`。
