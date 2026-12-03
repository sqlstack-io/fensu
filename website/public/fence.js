// Hero: the mark in dots, four planks and a post turning gently. Each plank picks the
// output below it. The planks take turns, pausing while the pointer is over the visual; pointing at
// a plank picks it. A click, tap, focus or arrow key stops the turns. A click knocks the nearest
// piece away from it, and it springs back with its label. With prefers-reduced-motion nothing moves.
(function () {
	var box = document.querySelector('[data-fence]');
	if (!box) return;
	var crook = box.dataset.fence === 'crook';
	var root = box.querySelector('.fence-mark');
	var tabs = Array.prototype.slice.call(box.querySelectorAll('[role=tab]'));
	var panes = tabs.map(function (t) { return document.getElementById(t.getAttribute('aria-controls')); });
	var holder = box.querySelector('.hv-panes');
	var labelled = tabs.some(function (t) { return t.classList.contains('fence-label'); });
	var reduced = matchMedia('(prefers-reduced-motion: reduce)');
	var narrow = matchMedia('(max-width: 620px)');
	var row = box.classList.contains('labels-row');
	function flat() { return row || narrow.matches; }
	var canvas = document.createElement('canvas');
	canvas.setAttribute('aria-hidden', 'true');
	root.prepend(canvas);
	var ctx = canvas.getContext('2d');
	box.classList.add('is-ready');

	var BASE = -0.42, SWAY = 0.3, PERIOD = 16, TILT = 0.24, HOLD = 6000, G = 0.05;
	var LIGHT = unit([-0.45, -0.6, 0.66]);
	// The logo's pieces in its 512px icon: planks slope down towards the post, the lower planks sit on
	// one line. Orange planks are "hot".
	var SHAPES = [
		{ poly: [[3, 138], [201, 183], [201, 263], [3, 228]], hot: 1, side: -1 },
		{ poly: [[3, 253], [201, 287], [201, 356], [3, 356]], hot: 0, side: -1 },
		{ poly: [[315, 178], [508, 134], [508, 226], [315, 260]], hot: 0, side: 1 },
		{ poly: [[315, 283], [508, 246], [508, 356], [315, 356]], hot: 1, side: 1 },
		{ poly: [[226, 121], [291, 121], [291, 388], [226, 388]], hot: 0, side: 0, post: 1 },
	];
	var pieces = SHAPES.map(build);
	var w = 0, h = 0, dpr = 1, scale = 0, cx = 0, cy = 0, cosA = 1, sinA = 0;
	var cosT = Math.cos(TILT), sinT = Math.sin(TILT);
	var phase = 0, last = 0, since = 0, frame = 0, onScreen = true;
	var active = -1, auto = true, held = false, typing = 0, kicks = [], hits = [];
	var accent, ink, bg;

	function unit(v) { var l = Math.hypot(v[0], v[1], v[2]); return [v[0] / l, v[1] / l, v[2] / l]; }
	function inside(poly, x, y) {
		for (var i = 0; i < poly.length; i += 1) {
			var a = poly[i], b = poly[(i + 1) % poly.length];
			if ((b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]) < 0) return false;
		}
		return true;
	}
	function build(s) {
		var poly = s.poly.map(function (p) { return [(p[0] - 256) / 256, (p[1] - 255) / 256]; });
		var D = s.post ? 0.12 : 0.09, faces = [], dots = [];
		var xs = poly.map(function (p) { return p[0]; }), ys = poly.map(function (p) { return p[1]; });
		var c = [xs.reduce(function (a, b) { return a + b; }) / 4, ys.reduce(function (a, b) { return a + b; }) / 4];
		[1, -1].forEach(function (f) {
			faces.push({ n: [0, 0, f], pts: poly.map(function (p) { return [p[0], p[1], f * D]; }) });
			for (var y = Math.min.apply(null, ys) + G / 2, row = 0; y < Math.max.apply(null, ys); y += G * 0.87, row += 1)
				for (var x = Math.min.apply(null, xs) + G / 2 + (row % 2) * G / 2; x < Math.max.apply(null, xs); x += G)
					if (inside(poly, x, y)) dots.push({ p: [x, y, f * D], f: faces.length - 1 });
		});
		poly.forEach(function (a, i) {
			var b = poly[(i + 1) % poly.length], dx = b[0] - a[0], dy = b[1] - a[1], len = Math.hypot(dx, dy);
			faces.push({ n: [dy / len, -dx / len, 0], pts: [[a[0], a[1], D], [b[0], b[1], D], [b[0], b[1], -D], [a[0], a[1], -D]] });
			for (var t = G / 2; t < len; t += G)
				for (var z = -D + G / 2; z < D; z += G * 0.87) dots.push({ p: [a[0] + (dx * t) / len, a[1] + (dy * t) / len, z], f: faces.length - 1 });
		});
		var edge = s.side < 0 ? Math.min.apply(null, xs) : Math.max.apply(null, xs);
		var ey = poly.filter(function (p) { return p[0] === edge; }).reduce(function (a, p, i, all) { return a + p[1] / all.length; }, 0);
		return { poly: poly, c: c, D: D, faces: faces, dots: dots, hot: s.hot, side: s.side, anchor: [edge, ey, s.side < 0 ? D : -D],
			glow: 0, target: 0, sep: 0, sepT: 0, crook: 0, crookT: 0, o: { x: 0, y: 0, vx: 0, vy: 0 } };
	}

	function rgb(value) {
		var hex = value.trim().replace('#', '');
		if (hex.length === 3) hex = hex.replace(/./g, '$&$&');
		var n = parseInt(hex, 16);
		return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
	}
	function mix(a, b, t) { return a.map(function (c, i) { return Math.round(c + (b[i] - c) * t); }); }
	function colours() {
		var s = getComputedStyle(document.documentElement);
		accent = rgb(s.getPropertyValue('--mark'));
		ink = rgb(s.getPropertyValue('--fg'));
		bg = rgb(s.getPropertyValue('--bg'));
	}
	function setAngle(a) { cosA = Math.cos(a); sinA = Math.sin(a); }
	function view(v) {
		var x = v[0] * cosA + v[2] * sinA, z = -v[0] * sinA + v[2] * cosA;
		return [x, v[1] * cosT + z * sinT, -v[1] * sinT + z * cosT];
	}
	function local(pc, x, y) {
		if (!pc.crook) return [x, y];
		var dx = x - pc.c[0], dy = y - pc.c[1], s = Math.sin(pc.crook), k = Math.cos(pc.crook);
		return [pc.c[0] + dx * k - dy * s, pc.c[1] + dx * s + dy * k];
	}
	function place(pc, p) {
		var q = local(pc, p[0], p[1]);
		var v = view([q[0] + pc.sep * pc.side + pc.o.x, q[1] + pc.o.y + Math.abs(pc.crook) * 0.3, p[2]]);
		var k = 3.2 / (3.2 - v[2]);
		return [cx + v[0] * scale * k, cy + v[1] * scale * k, v[2]];
	}
	function turn(pc, n) {
		var q = pc.crook ? local({ c: [0, 0], crook: pc.crook }, n[0], n[1]) : n;
		return view([q[0], q[1], n[2]]);
	}

	function layout() {
		w = root.clientWidth; h = root.clientHeight;
		if (!w) return;
		dpr = Math.min(devicePixelRatio || 1, 2);
		canvas.width = Math.round(w * dpr); canvas.height = Math.round(h * dpr);
		var room = labelled && !flat() ? (w - 2 * 150) / 2 : w * 0.4;
		scale = Math.max(40, Math.min(room, h * (row && !narrow.matches ? 0.44 : labelled && flat() ? 0.36 : 0.42)));
		cx = w * (labelled && !flat() ? 0.46 : 0.5); cy = h * (labelled && flat() ? 0.42 : 0.5);
		var tallest = 0;
		panes.forEach(function (p) { var was = p.hidden; p.hidden = false; tallest = Math.max(tallest, p.offsetHeight); p.hidden = was; });
		box.style.setProperty('--panes-max', tallest + 'px');
		if (active >= 0) holder.style.height = panes[active].offsetHeight + 'px';
	}
	function dots(points, size, colour, alpha) {
		ctx.beginPath();
		for (var p = 0; p < points.length; p += 2) { ctx.moveTo(points[p] + size, points[p + 1]); ctx.arc(points[p], points[p + 1], size, 0, Math.PI * 2); }
		ctx.globalAlpha = alpha; ctx.fillStyle = 'rgb(' + colour + ')'; ctx.fill(); ctx.globalAlpha = 1;
	}
	function draw() {
		if (!w) return;
		ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
		ctx.clearRect(0, 0, w, h);
		labels();
		setAngle(BASE + (reduced.matches ? 0 : SWAY * Math.sin(phase)));
		var dot = scale / 115;
		hits = [];
		pieces
			.map(function (pc, i) { return { pc: pc, i: i, z: place(pc, [pc.c[0], pc.c[1], 0])[2] }; })
			.sort(function (a, b) { return a.z - b.z; })
			.forEach(function (e) {
				var pc = e.pc, normals = pc.faces.map(function (f) { return turn(pc, f.n); });
				var shown = normals.map(function (n) { return n[2] > 0.01; });
				var paths = [];
				// Fill the faces first, so the dots of the pieces behind don't show through.
				pc.faces.forEach(function (f, k) {
					if (!shown[k]) return;
					var path = new Path2D();
					f.pts.forEach(function (p, j) { var q = place(pc, p); if (j) path.lineTo(q[0], q[1]); else path.moveTo(q[0], q[1]); });
					path.closePath();
					ctx.fillStyle = 'rgb(' + bg + ')'; ctx.fill(path);
					paths.push(path);
				});
				hits.push({ i: e.i, paths: paths });
				var light = normals.map(function (n) { return 0.2 + 0.8 * Math.max(0, n[0] * LIGHT[0] + n[1] * LIGHT[1] + n[2] * LIGHT[2]); });
				var buckets = [[], [], [], [], []];
				pc.dots.forEach(function (d) {
					if (!shown[d.f]) return;
					var q = place(pc, d.p);
					buckets[Math.min(4, Math.floor(light[d.f] * 5))].push(q[0], q[1]);
				});
				var base = pc.hot ? mix(accent, bg, 0.22) : mix(ink, bg, 0.38), bright = pc.hot ? accent : ink;
				var colour = mix(base, bright, pc.glow);
				buckets.forEach(function (pts, b) {
					if (!pts.length) return;
					var l = (b + 0.5) / 5;
					dots(pts, dot * (0.5 + 1.05 * l) * (1 + 0.15 * pc.glow), colour, Math.min(1, (0.45 + 0.55 * l) * (0.72 + 0.28 * pc.glow)));
				});
			});
	}
	// Labels sit at their plank's outer edge as the mark rests, and move with a knocked plank.
	function labels() {
		if (!labelled) return;
		setAngle(BASE);
		tabs.forEach(function (t, i) {
			if (!t.classList.contains('fence-label')) return;
			if (flat()) { t.style.removeProperty('--x'); t.style.removeProperty('--y'); return; }
			var q = place(pieces[i], pieces[i].anchor);
			t.style.setProperty('--x', q[0].toFixed(1) + 'px');
			t.style.setProperty('--y', q[1].toFixed(1) + 'px');
		});
	}
	function pieceAt(x, y) {
		for (var k = hits.length - 1; k >= 0; k -= 1)
			for (var j = 0; j < hits[k].paths.length; j += 1)
				if (ctx.isPointInPath(hits[k].paths[j], x * dpr, y * dpr)) return hits[k].i;
		return -1;
	}

	function play(pane) {
		var run = (typing += 1);
		var lines = Array.prototype.slice.call(pane.querySelectorAll('.ln:not(.tl)'));
		if (reduced.matches) return lines.forEach(function (l) { l.style.visibility = ''; });
		lines.forEach(function (l) { l.style.visibility = 'hidden'; });
		var k = 0;
		(function next() {
			if (run !== typing || k >= lines.length) return;
			var line = lines[k++], cmd = line.querySelector('.cmd');
			line.style.visibility = '';
			if (!cmd) return setTimeout(next, 45);
			var text = cmd.dataset.text || (cmd.dataset.text = cmd.textContent), c = 0;
			cmd.textContent = '';
			(function type() {
				if (run !== typing) return (cmd.textContent = text);
				cmd.textContent = text.slice(0, (c += 1));
				setTimeout(c < text.length ? type : next, c < text.length ? 26 : 360);
			})();
		})();
	}
	function show(i) {
		if (i === active) return;
		if (active >= 0) {
			var old = panes[active].querySelector('.cmd[data-text]');
			if (old) old.textContent = old.dataset.text;
		}
		active = i; since = 0;
		pieces.forEach(function (pc, k) {
			var on = k === i;
			// Crook: the plank for a fault hangs out of line; "In shape" puts every plank back.
			pc.target = crook && i === 3 ? 0.75 : on ? 1 : 0;
			pc.sepT = !crook && on ? 0.06 : 0;
			pc.crookT = crook && on && i < 3 ? pc.side * -0.16 : 0;
		});
		tabs.forEach(function (t, k) {
			t.setAttribute('aria-selected', String(k === i));
			t.tabIndex = k === i ? 0 : -1;
			panes[k].hidden = k !== i;
		});
		holder.style.height = panes[i].offsetHeight + 'px';
		play(panes[i]);
		wake();
	}
	function stop() { auto = false; }
	function pick(i) { stop(); show(i); }
	function ease(a, b, dt, ms) { return reduced.matches ? b : a + (b - a) * Math.min(1, dt / ms); }
	function tick(t) {
		frame = 0;
		var dt = last ? Math.min(t - last, 100) : 0;
		last = t;
		var moving = !reduced.matches && onScreen && !document.hidden;
		if (moving) phase += (dt / 1000) * ((Math.PI * 2) / PERIOD);
		if (moving && auto && !held && (since += dt) > HOLD) show((active + 1) % 4);
		var settling = kicks.length > 0;
		while (kicks.length && kicks[0].at <= t) { var k = kicks.shift(); k.o.vx += k.vx; k.o.vy += k.vy; }
		pieces.forEach(function (pc) {
			var o = pc.o, sub = dt / 4000;
			for (var n = 0; n < 4; n += 1) {
				o.vx += (-90 * o.x - 6 * o.vx) * sub; o.vy += (-90 * o.y - 6 * o.vy) * sub;
				o.x += o.vx * sub; o.y += o.vy * sub;
			}
			if (Math.abs(o.x) + Math.abs(o.y) + (Math.abs(o.vx) + Math.abs(o.vy)) / 20 > 0.0005) settling = true;
			else o.x = o.y = o.vx = o.vy = 0;
			pc.glow = ease(pc.glow, pc.target, dt, 180);
			pc.sep = ease(pc.sep, pc.sepT, dt, 160);
			pc.crook = ease(pc.crook, pc.crookT, dt, 220);
			if (Math.abs(pc.glow - pc.target) + Math.abs(pc.sep - pc.sepT) + Math.abs(pc.crook - pc.crookT) > 0.002) settling = true;
		});
		draw();
		if (moving || settling) frame = requestAnimationFrame(tick);
		else last = 0;
	}
	function wake() { if (!frame) frame = requestAnimationFrame(tick); }
	// The piece nearest the click is pushed away from it; the push carries, smaller, to its neighbours.
	function knock(x, y) {
		var at = performance.now(), V = 1.6, hit = pieceAt(x, y);
		var mid = pieces.map(function (pc) { return place(pc, [pc.c[0], pc.c[1], 0]); });
		var near = hit >= 0 ? hit : mid.reduce(function (b, m, i) { return Math.hypot(m[0] - x, m[1] - y) < Math.hypot(mid[b][0] - x, mid[b][1] - y) ? i : b; }, 0);
		pieces.forEach(function (pc, i) {
			var dx = mid[i][0] - x, dy = mid[i][1] - y, len = Math.hypot(dx, dy) || 1;
			var f = i === near ? 1 : 0.3 * Math.max(0, 1 - len / (scale * 1.6));
			if (f > 0) kicks.push({ o: pc.o, at: at + (i === near ? 0 : 70), vx: (dx / len) * V * f, vy: (dy / len) * V * f * 0.6 });
		});
		kicks.sort(function (a, b) { return a.at - b.at; });
	}

	box.addEventListener('mouseenter', function () { held = true; });
	box.addEventListener('mouseleave', function () { held = false; since = 0; });
	box.addEventListener('focusin', function (e) { if (e.target.getAttribute('role') === 'tab') stop(); });
	tabs.forEach(function (t, i) {
		t.addEventListener('mouseenter', function () { if (auto) show(i); });
		t.addEventListener('click', function () { pick(i); });
		t.addEventListener('keydown', function (e) {
			var step = { ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1 }[e.key];
			if (!step) return;
			e.preventDefault(); stop();
			var n = (i + step + 4) % 4;
			show(n); tabs[n].focus();
		});
	});
	canvas.addEventListener('pointermove', function (e) {
		var b = canvas.getBoundingClientRect(), i = pieceAt(e.clientX - b.left, e.clientY - b.top);
		canvas.style.cursor = i < 0 ? '' : 'pointer';
		if (i >= 0 && i < 4 && auto && e.pointerType === 'mouse') show(i);
	});
	canvas.addEventListener('click', function (e) {
		var b = canvas.getBoundingClientRect(), x = e.clientX - b.left, y = e.clientY - b.top, i = pieceAt(x, y);
		if (i >= 0 && i < 4) pick(i);
		if (reduced.matches) return;
		knock(x, y);
		wake();
	});
	new ResizeObserver(function () { layout(); draw(); }).observe(root);
	new IntersectionObserver(function (e) { onScreen = e[e.length - 1].isIntersecting; wake(); }).observe(root);
	if (document.fonts) document.fonts.ready.then(function () { layout(); draw(); });
	new MutationObserver(function () { colours(); draw(); }).observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme'] });
	document.addEventListener('visibilitychange', wake);
	reduced.addEventListener('change', wake);
	narrow.addEventListener('change', function () { layout(); draw(); });
	colours(); layout();
	show(0);
})();
