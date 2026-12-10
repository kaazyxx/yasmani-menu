// The Yasmani menu movie: draws a `yasmani::menu::View` in the style of the game's own menus. Yasmani
// calls `root.yasmani_set(...)` whenever the view changes and `root.yasmani_hide()` when the menu
// closes; the game draws the movie every frame by itself.
//
// Build: ./build.sh (needs Haxe 4); the output is committed as menu.swf. Preview with sample data:
// ./build.sh -D yasmani_preview_main (or _spawn), then open menu.swf in any SWF player.

import flash.display.GradientType;
import flash.display.Loader;
import flash.display.Shape;
import flash.display.Sprite;
import flash.text.Font;
import flash.text.TextField;
import flash.text.TextFieldAutoSize;
import flash.text.TextFormat;
import flash.text.TextFormatAlign;
import flash.events.Event;
import flash.net.URLRequest;

@:font("DejaVuSans.ttf", "\u0020-\u007E\u00A0-\u00FF\u2026\u203A")
class MenuFont extends Font {}

@:font("DejaVuSans-Bold.ttf", "\u0020-\u007E\u00A0-\u00FF\u2026\u203A")
class MenuFontBold extends Font {}

class MenuView extends Sprite {
	// Yasmani: a clean GTA-style mod menu. Stage pixels (the stage is 1920x1080).
	// Layout close to Menyoo DX12's look (our own drawing): a compact panel, stage pixels (1920x1080).
	static var X = 126.0;
	static var Y = 123.0;
	static inline var W = 380.0;
	static inline var HEAD_H = 78.0;
	static inline var ROW_H = 36.0;
	static inline var FOOT_H = 30.0;
	static inline var PAD = 12.0;
	static inline var R = 14.0;
	static inline var MAX_ROWS = 13;
	/** The whole menu is drawn at this size, growing from its top-left corner. */
	public static var SCALE = 1.0;
	/** Look set by `yasmani_style` (flags: 1 description, 2 footer, 4 counter, 8 logo, 16 header gradient, 32 centred labels, 64 bold options, 128 themed logo, 256 key hints). */
	static var FLAGS = 1 | 2 | 4 | 8 | 16 | 256;
	static var NAME = "YASMANI";
	// Brand colours, taken from the Projet Yasmani logo (branding/yasmani-logo.svg).
	static var SUN_TOP = 0x0B76E0;
	static var SUN_MID = 0x7B4FD8;
	static var SUN_PINK = 0xF0287A;
	static var SUN_RED = 0xFF5F5A;
	static var SUN_LOW = 0xFF9A3C;
	static var OUTLINE = 0x1C0430;
	static var RIM = 0x5B2AA3;
	static var ACCENT = 0x2EE6E6;
	static var ACCENT_DARK = 0x0E6F78;
	static var ACCENT_2 = 0x18B4C6;
	static var BANNER_TOP = 0x2EE6E6;
	static var BANNER_BOTTOM = 0x18B4C6;
	static var PANEL = 0x0E1A24;
	static var PANEL_ALPHA = 0.96;
	static var ROW_ALT = 0x0E1A24;
	static var HIGHLIGHT = 0xF7FAFB;
	static var TEXT = 0xE4EEF2;
	static var TEXT_DIM = 0x86A2AE;
	static var TEXT_DARK = 0x0A141B;
	static var RULE = 0x2EE6E6;

	var bg:Shape;
	var title:TextField;
	var counter:TextField;
	var labels:Array<TextField> = [];
	var details:Array<TextField> = [];
	var chevrons:Array<TextField> = [];
	var footer:TextField;
	var description:TextField;
	var hints:Array<TextField> = [];
	var regular:String;
	var bold:String;
	var hintShape:Shape;

	public function new() {
		super();
		Font.registerFont(MenuFont);
		Font.registerFont(MenuFontBold);
		regular = new MenuFont().fontName;
		bold = new MenuFontBold().fontName;
		bg = new Shape();
		bg.filters = [new flash.filters.DropShadowFilter(6, 90, 0x000000, 0.55, 18, 18, 1, 2)];
		addChild(bg);
		hintShape = new Shape();
		addChild(hintShape);
		title = text(bold, 30, 0xFFFFFF, TextFormatAlign.CENTER);
		title.filters = [new flash.filters.GlowFilter(0x06222A, 1.0, 4, 4, 8, 2)];
		counter = text(bold, 14, TEXT_DARK, TextFormatAlign.RIGHT);
		for (i in 0...MAX_ROWS) {
			labels.push(text(regular, 16, TEXT, TextFormatAlign.LEFT));
			details.push(text(regular, 13, TEXT, TextFormatAlign.CENTER));
			chevrons.push(text(bold, 16, TEXT_DIM, TextFormatAlign.RIGHT));
		}
		footer = text(bold, 14, TEXT_DARK, TextFormatAlign.LEFT);
		description = text(regular, 15, TEXT, TextFormatAlign.LEFT);
		description.wordWrap = true;
		description.multiline = true;
		for (i in 0...8) hints.push(text(i % 2 == 0 ? regular : bold, 13, i % 2 == 0 ? TEXT : TEXT_DARK, TextFormatAlign.CENTER));
		visible = false;
	}

	function rrect(x:Float, y:Float, w:Float, h:Float, r:Float, color:Int, alpha:Float, ?g:flash.display.Graphics) {
		var gr = g == null ? bg.graphics : g;
		gr.beginFill(color, alpha);
		gr.drawRoundRect(x, y, w, h, r, r);
		gr.endFill();
	}

	function text(font:String, size:Int, color:Int, align:TextFormatAlign):TextField {
		var t = new TextField();
		t.embedFonts = true;
		t.selectable = false;
		t.defaultTextFormat = new TextFormat(font, size, color, null, null, null, null, null, align);
		addChild(t);
		return t;
	}

	function place(t:TextField, x:Float, y:Float, w:Float, h:Float, s:String, ?color:Int) {
		t.x = x;
		t.y = y;
		t.width = w;
		t.height = h;
		t.text = s;
		if (color != null) t.textColor = color;
	}

	function rect(x:Float, y:Float, w:Float, h:Float, color:Int, alpha:Float) {
		bg.graphics.beginFill(color, alpha);
		bg.graphics.drawRect(x, y, w, h);
		bg.graphics.endFill();
	}

	function vgradient(x:Float, y:Float, w:Float, h:Float, top:Int, bottom:Int) {
		var m = new flash.geom.Matrix();
		m.createGradientBox(w, h, Math.PI / 2, x, y);
		bg.graphics.beginGradientFill(flash.display.GradientType.LINEAR, [top, bottom], [1.0, 1.0], [0, 255], m);
		bg.graphics.drawRect(x, y, w, h);
		bg.graphics.endFill();
	}

	function hgradient(x:Float, y:Float, w:Float, h:Float) {
		var m = new flash.geom.Matrix();
		m.createGradientBox(w, h, 0, x, y);
		bg.graphics.beginGradientFill(flash.display.GradientType.LINEAR,
			[SUN_TOP, SUN_MID, SUN_PINK, SUN_RED, SUN_LOW], [1.0, 1.0, 1.0, 1.0, 1.0], [0, 64, 140, 200, 255], m);
		bg.graphics.drawRect(x, y, w, h);
		bg.graphics.endFill();
	}

	/**
	 * The Projet Yasmani logo's brush "Y", drawn from the logo's own SVG paths (branding/yasmani-logo.svg):
	 * three round-capped strokes (two arms, then the tail), each a filled polygon so the sunset
	 * gradient fills it. Drawn three times, narrower each time: dark outline, purple rim, colour.
	 */
	function brushY(x:Float, y:Float, k:Float) {
		// Endpoints and half-widths in the logo's 1024-unit space (SVG: stroke widths 190 / 146 / 112).
		var strokes = [
			{ax: 318.0, ay: 250.0, cx: 372.0, cy: 360.0, bx: 492.0, by: 575.0},
			{ax: 742.0, ay: 178.0, cx: 660.0, cy: 330.0, bx: 492.0, by: 575.0},
			{ax: 492.0, ay: 575.0, cx: 476.0, cy: 640.0, bx: 452.0, by: 760.0}
		];
		var passes = [
			{hw: 95.0, color: OUTLINE, fill: false},
			{hw: 73.0, color: RIM, fill: false},
			{hw: 56.0, color: 0, fill: true}
		];
		for (pass in passes) {
			if (pass.fill) {
				var m = new flash.geom.Matrix();
				m.createGradientBox(600 * k, 620 * k, Math.PI / 2, x + 180 * k, y + 160 * k);
				bg.graphics.beginGradientFill(GradientType.LINEAR, [SUN_TOP, SUN_MID, SUN_PINK, SUN_LOW],
					[1.0, 1.0, 1.0, 1.0], [0, 95, 175, 255], m);
			} else {
				bg.graphics.beginFill(pass.color, 1.0);
			}
			for (st in strokes) strokeShape(st.ax, st.ay, st.cx, st.cy, st.bx, st.by, pass.hw * k, x, y, k);
			bg.graphics.endFill();
		}
	}

	/** A quadratic stroke as a filled polygon: the curve offset both sides, round caps at both ends. */
	function strokeShape(ax:Float, ay:Float, cx:Float, cy:Float, bx:Float, by:Float, hw:Float, ox:Float, oy:Float, k:Float) {
		var N = 16;
		var left:Array<Float> = [], right:Array<Float> = [];
		for (i in 0...N + 1) {
			var t = i / N;
			var px = (1 - t) * (1 - t) * ax + 2 * (1 - t) * t * cx + t * t * bx;
			var py = (1 - t) * (1 - t) * ay + 2 * (1 - t) * t * cy + t * t * by;
			var tx = 2 * (1 - t) * (cx - ax) + 2 * t * (bx - cx);
			var ty = 2 * (1 - t) * (cy - ay) + 2 * t * (by - cy);
			var len = Math.sqrt(tx * tx + ty * ty);
			if (len < 1e-6) len = 1.0;
			var nx = -ty / len * hw, ny = tx / len * hw;
			left.push(ox + px * k + nx); left.push(oy + py * k + ny);
			right.push(ox + px * k - nx); right.push(oy + py * k - ny);
		}
		var g = bg.graphics;
		g.moveTo(left[0], left[1]);
		for (i in 1...N + 1) g.lineTo(left[2 * i], left[2 * i + 1]);
		// round cap at b (sweep from the left side round to the right side, through the tangent)
		var bcx = ox + bx * k, bcy = oy + by * k;
		var tanB = Math.atan2(by - cy, bx - cx);
		for (a in 1...8) {
			var ang = tanB - Math.PI / 2 + a * Math.PI / 8;
			g.lineTo(bcx + Math.cos(ang) * hw, bcy + Math.sin(ang) * hw);
		}
		g.lineTo(right[2 * N], right[2 * N + 1]);
		for (i in 1...N + 1) g.lineTo(right[2 * (N - i)], right[2 * (N - i) + 1]);
		// round cap at a
		var acx = ox + ax * k, acy = oy + ay * k;
		var tanA = Math.atan2(cy - ay, cx - ax);
		for (a in 1...8) {
			var ang2 = tanA + Math.PI / 2 + a * Math.PI / 8;
			g.lineTo(acx + Math.cos(ang2) * hw, acy + Math.sin(ang2) * hw);
		}
		g.lineTo(left[0], left[1]);
	}

	/**
	 * Shows the menu.
	 * - `rows`: one row per line; each line is `kind \t label \t detail`, kind being `a` (action),
	 *   `s` (submenu), `0` / `1` (toggle off / on).
	 * - `highlighted`: index into `rows`, or -1.
	 * - `search`: the search text, or null for a page without a search field.
	 */
	@:keep public function yasmani_set(titleText:String, search:String, counterText:String, rows:String, highlighted:Int,
			descriptionText:String):Bool {
		bg.graphics.clear();
		hintShape.graphics.clear();
		var lines = rows == null || rows == "" ? [] : rows.split("\n");
		var n = lines.length == 0 ? 1 : lines.length;
		var bodyH = n * ROW_H + 10;
		var totalH = HEAD_H + bodyH + (FLAGS & 2 != 0 ? FOOT_H : 0);
		var g = bg.graphics;

		// Panel: rounded, cyan rim, dark navy body.
		rrect(X - 2, Y - 2, W + 4, totalH + 4, R + 4, ACCENT, 0.9);
		rrect(X, Y, W, totalH, R, PANEL, PANEL_ALPHA);

		// Header: bright band (gradient), our own fine diagonal pattern, title with a dark outline.
		var m = new flash.geom.Matrix();
		m.createGradientBox(W, HEAD_H, Math.PI / 2, X, Y);
		if (FLAGS & 16 != 0) g.beginGradientFill(flash.display.GradientType.LINEAR, [ACCENT, ACCENT_2], [1.0, 1.0], [0, 255], m)
		else g.beginFill(ACCENT, 1.0);
		g.drawRoundRectComplex(X, Y, W, HEAD_H, R, R, 0, 0);
		g.endFill();
		g.lineStyle(1, 0xFFFFFF, 0.12);
		var k = 0.0;
		while (k < W + HEAD_H) {
			var x0 = X + k, y0 = Y;
			var x1 = X + k - HEAD_H, y1 = Y + HEAD_H;
			if (x1 < X) { y1 = Y + (x0 - X); x1 = X; }
			if (x0 > X + W) { y0 = Y + (x0 - (X + W)); x0 = X + W; }
			if (y1 > y0) { g.moveTo(x0, y0); g.lineTo(x1, y1); }
			k += 14;
		}
		g.lineStyle();
		if (FLAGS & 8 != 0) brushY(X + 10, Y + 14, 0.06);
		var page = titleText == null || titleText == "" || titleText == "YASMANI" ? NAME : titleText;
		place(title, X + 56, Y + 16, W - 112, 44, search == null ? page : "Recherche : " + search + "_");
		// Search button: a dark disc with a magnifier.
		var sx = X + W - 30, sy = Y + HEAD_H / 2;
		g.beginFill(0x0A1A20, 0.85);
		g.drawCircle(sx, sy, 15);
		g.endFill();
		g.lineStyle(2, 0xFFFFFF, 0.9);
		g.drawCircle(sx - 2, sy - 2, 6);
		g.moveTo(sx + 2.5, sy + 2.5);
		g.lineTo(sx + 8, sy + 8);
		g.lineStyle();

		// Rows.
		var y = Y + HEAD_H + 6;
		for (i in 0...MAX_ROWS) {
			var on = i < lines.length;
			labels[i].visible = on;
			details[i].visible = false;
			chevrons[i].visible = false;
			if (!on) continue;
			var f = lines[i].split("\t");
			var kind = f[0];
			var hi = i == highlighted;
			var label = f.length > 1 ? f[1] : "";
			var detail = f.length > 2 ? f[2] : "";
			if (kind == "h") {
				// Section caption: thin cyan rules around a small uppercase title.
				g.lineStyle(1, RULE, 0.6);
				g.moveTo(X + PAD, y + ROW_H / 2); g.lineTo(X + W / 2 - 110, y + ROW_H / 2);
				g.moveTo(X + W / 2 + 110, y + ROW_H / 2); g.lineTo(X + W - PAD, y + ROW_H / 2);
				g.lineStyle();
				var lf = labels[i].defaultTextFormat; lf.align = TextFormatAlign.CENTER; lf.size = 11; lf.font = bold;
				labels[i].defaultTextFormat = lf;
				place(labels[i], X + W / 2 - 110, y + 10, 220, ROW_H, label.toUpperCase(), ACCENT);
				y += ROW_H;
				continue;
			}
			if (hi) rrect(X + 8, y + 3, W - 16, ROW_H - 6, ROW_H - 6, HIGHLIGHT, 1.0);
			var color = hi ? TEXT_DARK : TEXT;
			// Small icon: a square for submenus, a ring otherwise.
			if (kind == "s") rrect(X + 18, y + 14, 8, 8, 3, hi ? TEXT_DARK : ACCENT, 1.0);
			else {
				g.lineStyle(1.5, hi ? TEXT_DARK : ACCENT, 1.0);
				g.drawCircle(X + 22, y + ROW_H / 2, 3.5);
				g.lineStyle();
			}
			var lf = labels[i].defaultTextFormat;
			lf.font = (hi || FLAGS & 64 != 0) ? bold : regular;
			lf.size = 16;
			lf.align = FLAGS & 32 != 0 ? TextFormatAlign.CENTER : TextFormatAlign.LEFT;
			labels[i].defaultTextFormat = lf;
			var right = 34.0;
			switch (kind) {
				case "s":
					chevrons[i].visible = true;
					place(chevrons[i], X + W - PAD - 24, y + 7, 22, ROW_H, "›", hi ? TEXT_DARK : TEXT_DIM);
					right = 34;
				case "1", "0":
					g.beginFill(kind == "1" ? 0x3BD16F : 0x5A6670, 1.0);
					g.drawCircle(X + W - PAD - 12, y + ROW_H / 2, 6);
					g.endFill();
					right = 34;
				default:
					if (detail != "") {
						var pw = Math.min(150.0, 14.0 + detail.length * 7.2);
						rrect(X + W - PAD - 6 - pw, y + 7, pw, ROW_H - 14, ROW_H - 14, hi ? 0x23333E : 0x1E2E3A, 1.0);
						details[i].visible = true;
						place(details[i], X + W - PAD - 6 - pw, y + 9, pw, ROW_H - 14, detail, 0xDCEBF0);
						right = pw + 22;
					}
			}
			place(labels[i], X + 36, y + 7, W - 36 - right - PAD, ROW_H, label, color);
			y += ROW_H;
		}
		if (lines.length == 0) {
			labels[0].visible = true;
			place(labels[0], X + 36, y + 7, W - 60, ROW_H, "Aucune correspondance", TEXT_DIM);
			y += ROW_H;
		}

		// Footer: cyan strip, menu key and name at left, position at right.
		var fy = Y + HEAD_H + bodyH;
		footer.visible = FLAGS & 2 != 0;
		counter.visible = FLAGS & 2 != 0 && FLAGS & 4 != 0;
		if (FLAGS & 2 != 0) {
			var fm = new flash.geom.Matrix();
			fm.createGradientBox(W, FOOT_H, 0, X, fy);
			g.beginGradientFill(flash.display.GradientType.LINEAR, [ACCENT_2, ACCENT], [1.0, 1.0], [0, 255], fm);
			g.drawRoundRectComplex(X, fy, W, FOOT_H, 0, 0, R, R);
			g.endFill();
			place(footer, X + PAD, fy + 6, W / 2, FOOT_H, "F4  •  " + NAME, TEXT_DARK);
			place(counter, X + W - PAD - 120, fy + 6, 120, FOOT_H, counterText == null ? "" : StringTools.replace(counterText, "/", " / "), TEXT_DARK);
		}

		// Description under the panel.
		var hasDescription = FLAGS & 1 != 0 && descriptionText != null && descriptionText != "";
		description.visible = hasDescription;
		if (hasDescription) {
			var dy = Y + totalH + 10;
			place(description, X + PAD, dy + 8, W - 2 * PAD, 60, descriptionText, TEXT);
			description.autoSize = TextFieldAutoSize.LEFT;
			rrect(X, dy, W, description.height + 16, 10, PANEL, 0.92);
			rrect(X, dy, 4, description.height + 16, 2, ACCENT, 1.0);
		}

		// Key hints, bottom right of the screen (stage coordinates, whatever the menu's scale).
		var show = FLAGS & 256 != 0;
		for (t in hints) t.visible = show;
		if (show) {
			var items = [["Retour", "BKSP"], ["Valider", "ENTRÉE"], ["Épingler", "TAB"], ["Page", "PGUP / PGDN"]];
			var s = 1 / SCALE;
			var hx = (1920 - 560 - x) * s, hy = (1080 - 58 - this.y) * s;
			rrect(hx, hy, 540 * s, 34 * s, 10 * s, 0x0A141B, 0.88, hintShape.graphics);
			hintShape.graphics.lineStyle(1, ACCENT, 0.7);
			hintShape.graphics.moveTo(hx + 10 * s, hy + 34 * s); hintShape.graphics.lineTo(hx + 530 * s, hy + 34 * s);
			hintShape.graphics.lineStyle();
			var cx = hx + 12 * s;
			for (j in 0...4) {
				var lab = hints[j * 2], cap = hints[j * 2 + 1];
				var lw = (items[j][0].length * 7.5 + 6) * s, cw = (items[j][1].length * 7.6 + 14) * s;
				lab.scaleX = lab.scaleY = s;
				cap.scaleX = cap.scaleY = s;
				place(lab, cx, hy + 8 * s, lw / s, 22, items[j][0], TEXT);
				cx += lw;
				rrect(cx, hy + 7 * s, cw, 20 * s, 8 * s, 0xF2F6F7, 1.0, hintShape.graphics);
				place(cap, cx, hy + 9 * s, cw / s, 22, items[j][1], TEXT_DARK);
				cx += cw + 14 * s;
			}
		}
		visible = true;
		return true;
	}

	/**
	 * Menu look, set by the trainer's Settings > Theme (all colours 0xRRGGBB; position in stage
	 * pixels; scale and panel alpha in hundredths). Takes effect at the next `yasmani_set`.
	 */
	@:keep public function yasmani_style(x:Int, y:Int, scale:Int, accent:Int, accent2:Int, bannerTop:Int, bannerBottom:Int,
			panel:Int, panelAlpha:Int, highlight:Int, textColor:Int, textDim:Int, rowAlt:Int, flags:Int, name:String):Bool {
		X = x;
		Y = y;
		SCALE = scale / 100.0;
		ACCENT = accent;
		ACCENT_DARK = accent;
		ACCENT_2 = accent2;
		BANNER_TOP = bannerTop;
		BANNER_BOTTOM = bannerBottom;
		PANEL = panel;
		PANEL_ALPHA = panelAlpha / 100.0;
		HIGHLIGHT = highlight;
		TEXT = textColor;
		TEXT_DIM = textDim;
		ROW_ALT = rowAlt;
		FLAGS = flags;
		if (FLAGS & 128 != 0) {
			SUN_TOP = accent;
			SUN_MID = accent;
			SUN_PINK = accent;
			SUN_RED = accent2;
			SUN_LOW = accent2;
		}
		if (name != null && name != "") NAME = name;
		scaleX = scaleY = SCALE;
		this.x = X * (1 - SCALE);
		this.y = Y * (1 - SCALE);
		var align = FLAGS & 32 != 0 ? TextFormatAlign.CENTER : TextFormatAlign.LEFT;
		for (t in labels) {
			var f = t.defaultTextFormat;
			f.align = align;
			f.font = FLAGS & 64 != 0 ? bold : regular;
			t.defaultTextFormat = f;
		}
		return true;
	}

	@:keep public function yasmani_hide():Bool {
		visible = false;
		return true;
	}
}

/**
 * Images a mod shows on screen (game textures, by `img://<dictionary key>/<texture hash>`), on a
 * layer under the menu. Yasmani calls `root.yasmani_images(spec)` with the whole set whenever it
 * changes: one image per line, `url \t x \t y \t width \t height` in stage pixels (1920x1080).
 */
class ImageLayer extends Sprite {
	var shown:Map<String, Loader> = new Map();

	public function new() {
		super();
	}

	@:keep public function yasmani_images(spec:String):Bool {
		var keep = new Map<String, Bool>();
		var lines = spec == null || spec == "" ? [] : spec.split("\n");
		for (line in lines) {
			var f = line.split("\t");
			if (f.length < 5) continue;
			var key = line;
			keep.set(key, true);
			if (shown.exists(key)) continue;
			var l = new Loader();
			l.x = Std.parseFloat(f[1]);
			l.y = Std.parseFloat(f[2]);
			var w = Std.parseFloat(f[3]), h = Std.parseFloat(f[4]);
			l.contentLoaderInfo.addEventListener(Event.COMPLETE, function(_) {
				l.width = w;
				l.height = h;
			});
			l.load(new URLRequest(f[0]));
			addChild(l);
			shown.set(key, l);
		}
		for (key in [for (k in shown.keys()) k]) {
			if (!keep.exists(key)) {
				var l = shown.get(key);
				removeChild(l);
				l.unload();
				shown.remove(key);
			}
		}
		return true;
	}
}

/**
 * HUD drawn by the trainer even with the menu closed (Settings > HUD): one item per line,
 * fields separated by tabs, stage pixels (1920x1080):
 *   `cross 	 style(1 dot, 2 cross, 3 tactical, 4 circle) 	 colour`
 *   `bars 	 height`                        (cinema letterbox)
 *   `clock 	 x 	 y 	 radius 	 hour 	 minute 	 colour`   (analogue face)
 *   `text 	 x 	 y 	 size 	 colour 	 text`
 */
class HudLayer extends Sprite {
	var g:Shape;
	var texts:Array<TextField> = [];
	var font:String;

	public function new(font:String) {
		super();
		this.font = font;
		g = new Shape();
		addChild(g);
	}

	@:keep public function yasmani_hud(spec:String):Bool {
		g.graphics.clear();
		for (t in texts) t.visible = false;
		var used = 0;
		var lines = spec == null || spec == "" ? [] : spec.split("
");
		for (line in lines) {
			var f = line.split("	");
			switch (f[0]) {
				case "cross":
					var c = Std.parseInt(f[2]);
					var cx = 960.0, cy = 540.0;
					switch (Std.parseInt(f[1])) {
						case 1:
							g.graphics.beginFill(c, 0.9);
							g.graphics.drawCircle(cx, cy, 3);
							g.graphics.endFill();
						case 2:
							g.graphics.lineStyle(2, c, 0.9);
							g.graphics.moveTo(cx - 12, cy); g.graphics.lineTo(cx + 12, cy);
							g.graphics.moveTo(cx, cy - 12); g.graphics.lineTo(cx, cy + 12);
							g.graphics.lineStyle();
						case 3:
							g.graphics.lineStyle(2, c, 0.9);
							g.graphics.moveTo(cx - 18, cy); g.graphics.lineTo(cx - 6, cy);
							g.graphics.moveTo(cx + 6, cy); g.graphics.lineTo(cx + 18, cy);
							g.graphics.moveTo(cx, cy - 18); g.graphics.lineTo(cx, cy - 6);
							g.graphics.moveTo(cx, cy + 6); g.graphics.lineTo(cx, cy + 18);
							g.graphics.lineStyle();
							g.graphics.beginFill(c, 0.9);
							g.graphics.drawCircle(cx, cy, 1.5);
							g.graphics.endFill();
						default:
							g.graphics.lineStyle(2, c, 0.9);
							g.graphics.drawCircle(cx, cy, 10);
							g.graphics.lineStyle();
					}
				case "bars":
					var h = Std.parseFloat(f[1]);
					g.graphics.beginFill(0x000000, 1.0);
					g.graphics.drawRect(0, 0, 1920, h);
					g.graphics.drawRect(0, 1080 - h, 1920, h);
					g.graphics.endFill();
				case "clock":
					var x = Std.parseFloat(f[1]), y = Std.parseFloat(f[2]), r = Std.parseFloat(f[3]);
					var hh = Std.parseFloat(f[4]), mm = Std.parseFloat(f[5]), c = Std.parseInt(f[6]);
					g.graphics.beginFill(0x000000, 0.45);
					g.graphics.drawCircle(x, y, r);
					g.graphics.endFill();
					g.graphics.lineStyle(2, c, 0.9);
					g.graphics.drawCircle(x, y, r);
					for (k in 0...12) {
						var a = k * Math.PI / 6;
						g.graphics.moveTo(x + Math.sin(a) * r * 0.85, y - Math.cos(a) * r * 0.85);
						g.graphics.lineTo(x + Math.sin(a) * r * 0.95, y - Math.cos(a) * r * 0.95);
					}
					var ah = (hh % 12 + mm / 60) * Math.PI / 6, am = mm * Math.PI / 30;
					g.graphics.lineStyle(3, c, 1.0);
					g.graphics.moveTo(x, y); g.graphics.lineTo(x + Math.sin(ah) * r * 0.5, y - Math.cos(ah) * r * 0.5);
					g.graphics.lineStyle(2, c, 1.0);
					g.graphics.moveTo(x, y); g.graphics.lineTo(x + Math.sin(am) * r * 0.8, y - Math.cos(am) * r * 0.8);
					g.graphics.lineStyle();
				case "text":
					if (used >= texts.length) {
						var t = new TextField();
						t.embedFonts = true;
						t.selectable = false;
						t.autoSize = TextFieldAutoSize.LEFT;
						addChild(t);
						texts.push(t);
					}
					var t = texts[used++];
					t.defaultTextFormat = new TextFormat(font, Std.parseInt(f[3]), Std.parseInt(f[4]));
					t.x = Std.parseFloat(f[1]);
					t.y = Std.parseFloat(f[2]);
					t.text = f.length > 5 ? f[5] : "";
					t.visible = true;
				default:
			}
		}
		visible = lines.length > 0;
		return true;
	}
}

/** Entry point: the movie's root is Haxe's boot clip, so the menu is added to it. */
class Menu {
	static function main() {
		// The movie's root is Haxe's boot clip: put the menu on it and publish the two entry points
		// there, as `root.yasmani_set` / `root.yasmani_hide` (fields MenuBuild adds to it).
		var m = new MenuView();
		var images = new ImageLayer();
		var hud = new HudLayer(new MenuFont().fontName);
		var root:Dynamic = flash.Lib.current;
		root.addChild(images);
		root.addChild(hud);
		root.addChild(m);
		root.yasmani_images = images.yasmani_images;
		root.yasmani_set = m.yasmani_set;
		root.yasmani_hide = m.yasmani_hide;
		root.yasmani_style = m.yasmani_style;
		root.yasmani_hud = hud.yasmani_hud;
		#if yasmani_preview_images
		images.yasmani_images("https://example.org/x.png\t100\t100\t256\t256");
		#end
		#if yasmani_preview_main
		m.yasmani_set("YASMANI", null, "1/2", "s\tSpawn vehicle\t\n1\tInvincible\t", 0, "Pick a vehicle to spawn next to you.");
		#elseif yasmani_preview_spawn
		m.yasmani_set("Spawn vehicle", "ban", "2/4",
			"a\tBanshee\tBravado\na\tBanshee 900R\tBravado\na\tBanshee GTS\tBravado\na\tBandito\tBF", 1, "");
		#end
	}
}
