--!nonstrict
-- «Rieles»: 400 metros sobre cinco vías. Estación, puente del cañón, mina de cristal y paso nevado.
-- Las vías 1, 3 y 5 tienen vagones parados y barreras; por la 2 y la 4 pasan trenes, avisados con luz roja y silbato.
local Fx = require(script.Parent:WaitForChild("Fx"))
local Kit = require(script.Parent:WaitForChild("Kit"))
local Calidad = require(script.Parent:WaitForChild("Calidad"))
local Efectos = require(script.Parent:WaitForChild("Efectos"))
local Ruta = require(script.Parent:WaitForChild("Ruta"))
local V, C, M = Vector3.new, Color3.fromRGB, Enum.Material

local R = Ruta.heredar()
R.nombre = "rieles"
R.TOTAL, R.CONTROL, R.UNI = 400, 50, "m"
R.META = "¡LLEGASTE A LA ESTACIÓN!"
R.ORIGEN = V(-3000, 0, 3000)
R.LARGO = 3.5
R.AGUA = -2
R.VEL = 21
R.ANCHO = 50
R.RMETA = 22
local O = R.ORIGEN
R.ZONAS = {
	{ hasta = 100, nombre = "La Estación", cielo = C(190, 226, 255), hora = 13.5, bruma = 1.2 },
	{ hasta = 200, nombre = "Puente del Cañón", cielo = C(255, 190, 140), hora = 17, bruma = 2, aire = { tex = "polvo", color = C(255, 206, 160), tam = { 3, 8 }, transp = { 1, 0.84, 1 }, vida = { 2, 4 }, vel = { 3, 8 }, abre = 180, rate = 6, giro = 30 } },
	{ hasta = 300, nombre = "Mina de Cristal", cielo = C(96, 80, 170), hora = 0.3, bruma = 0.6, aire = { tex = "destello", color = { C(150, 240, 255), C(210, 150, 255) }, tam = { 0, 0.8, 0 }, vida = { 1.5, 3 }, vel = 1, abre = 180, rate = 24, luz = 1 } },
	{ hasta = 401, nombre = "Paso Nevado", cielo = C(224, 238, 255), hora = 10.5, bruma = 2.4, aire = { tex = "copo", tam = { 0.45, 0.45 }, transp = { 0.1, 0.1, 1 }, vida = { 3, 5 }, vel = { 1, 3 }, abre = 180, acel = V(2, -5, 0), rate = 40, luz = 0.5, giro = 90 } },
}
local VIAS = { -24, -12, 0, 12, 24 }
local HUECOS = { 117, 133, 166, 184 } -- tablones rotos del puente (2,3 m)
local HUECO = 2.3

local function suave(a: number, b: number, x: number): number
	local t = math.clamp((x - a) / (b - a), 0, 1)
	return t * t * (3 - 2 * t)
end
local function curva(p: number): number
	return math.sin(p / 64 + 0.6) * 44
end
function R.lugar(p: number): Vector3
	return O + V(curva(p) - curva(0), 40, -p * 3.5)
end

function R.nuevo(ctx: any)
	return Ruta.crear(R, ctx)
end

-- Tren (parado o en marcha): lista de modelos con su desfase en metros hacia atrás.
local COLORES = { C(255, 96, 96), C(80, 160, 255), C(255, 196, 60), C(100, 214, 130), C(186, 122, 255), C(255, 146, 80), C(240, 244, 255) }

function R:construir()
	self.trenes = {}
	self.sigTren = { [2] = 2.5, [4] = 5 }
	local azar = Random.new(77)
	local x0 = curva(0)
	-- ───── Terreno
	self:terreno(128, -1536, -24, 140, function(x, z)
		local p = -z / 3.5
		local d = math.abs(x - (curva(p) - x0))
		local borde = suave(158, 120, d)
		local h = 37.4
		if p > 92 and p < 206 then
			-- Cañón con río al fondo y paredes a los lados.
			local k = suave(94, 104, p) * (1 - suave(196, 206, p))
			local fondo = -14 + suave(26, 60, d) * 10 + suave(66, 84, d) * (34 + math.noise(x / 24, z / 24, 2) * 26)
			h += (fondo - h) * k
		elseif p >= 206 and p < 306 then
			h += suave(204, 216, p) * (1 - suave(294, 306, p)) * suave(48, 70, d) * (64 + math.noise(x / 26, z / 26, 5) * 40)
		elseif p >= 306 then
			h += suave(46, 104, d) * (22 + math.noise(x / 34, z / 34, 9) * 40)
		end
		if p < -14 or p > 418 then
			h -= math.min(60, math.max(-14 - p, p - 418) * 3)
		end
		return h * borde - 24 * (1 - borde)
	end, function(x, z, h, y)
		local p = -z / 3.5
		local d = math.abs(x - (curva(p) - x0))
		if p < 96 then
			return if h < 8 then M.Sand elseif d < 34 then M.Ground elseif math.noise(x / 20, z / 20) > 0.1 then M.LeafyGrass else M.Grass
		elseif p < 204 then
			return if h < 4 then M.Sand elseif math.floor(y / 9) % 2 == 0 then M.Sandstone else M.Sand
		elseif p < 304 then
			return if h > 84 then M.Snow else M.Slate
		end
		return if d > 60 and math.noise(x / 14, z / 14, 4) > 0.22 then M.Rock else M.Snow
	end)

	-- ───── Vías y piso (con huecos en el puente)
	local paso = 20 / 3.5
	local cortes = { -12 }
	for _, h in HUECOS do
		table.insert(cortes, h)
		table.insert(cortes, h + HUECO)
	end
	table.insert(cortes, 412)
	for i = 1, #cortes, 2 do
		local a, z = cortes[i], cortes[i + 1]
		local n = math.max(1, math.ceil((z - a) / paso))
		local l = (z - a) / n
		for k = 0, n - 1 do
			local p = a + k * l
			local cf, largo = self:tramo(p, p + l)
			for j, x in VIAS do
				Kit.malla("via", cf * CFrame.new(x, 0, 0), V(1, 1, largo / 20 * 1.01), { Parent = self:sec(p), Color = if p > 300 then C(226, 234, 250) elseif p > 200 then C(196, 190, 226) else Color3.new(1, 1, 1) })
				local _ = j
			end
			self:solido(p, cf * CFrame.new(0, -1.05, 0), V(64, 2, largo + 0.5))
		end
	end
	for _, h in HUECOS do
		-- Solo quedan los rieles en el aire: hay que saltar.
		for _, x in VIAS do
			for _, s in { -3, 3 } do
				Kit.humo({ Size = V(0.75, 0.9, HUECO * 3.5 + 1), CFrame = self:en(h + HUECO / 2, x + s, 0.7), Color = C(170, 182, 208), Parent = self:sec(h) })
			end
		end
		for _, q in { h - 0.4, h + HUECO + 0.4 } do
			for x = -30, 30, 4 do
				Kit.humo({ Size = V(3.2, 0.5, 1.4 + azar:NextNumber(0, 1.6)), CFrame = self:en(q, x, 0.1) * CFrame.Angles(0, azar:NextNumber(-0.3, 0.3), azar:NextNumber(-0.1, 0.1)), Material = M.Wood, Color = C(150, 98, 60), Parent = self:sec(h) })
			end
		end
		local av = self:pon("senalTren", h - 5, 33, 0, 0, 0.8)
		Kit.cartel(av, "¡SALTA!", { ancho = 9, alto = 3, y = 11, color = C(255, 226, 92), lejos = 160 })
	end
	for p = -10, 405, 7 do
		if p < 98 or p > 202 then
			for _, s in { -1, 1 } do
				self:solido(p, self:en(p + 3.5, s * 32.6, 9), V(1.5, 22, 26))
			end
		end
	end
	self:solido(0, self:en(-9, 0, 9), V(66, 22, 2))
	for _, x in VIAS do
		self:pon("portonTren", -8, x, 0, 0, 0.8)
	end

	-- ───── Vagones parados, rampas y barreras en las vías 1, 3 y 5
	local previa = 0
	local p = 15
	while p < 386 do
		local m = p % 50
		local libre = m < 6 or m > 38
		for _, h in HUECOS do
			libre = libre or math.abs(p + 4 - h) < 13
		end
		if not libre then
			local tipo = azar:NextInteger(1, 3)
			if tipo == previa then
				tipo = tipo % 3 + 1
			end
			previa = tipo
			local abierta = azar:NextInteger(1, 3) * 2 - 1
			for v = 1, 5, 2 do
				local x = VIAS[v]
				local clase = if tipo == 1 then "tren" elseif tipo == 2 then "barrera" elseif v == abierta then "barrera" else "tren"
				if tipo == 1 and v == abierta then
					clase = if azar:NextNumber() < 0.75 then "rampa" else "libre"
				end
				if clase == "tren" or clase == "rampa" then
					local q = if clase == "rampa" then p + 7.5 else p + 4
					local modelo = if azar:NextNumber() < 0.5 then "vagonCarga" else "vagon"
					self:pon(modelo, q, x, 1.1, 0, 1, { Color = COLORES[azar:NextInteger(1, #COLORES)] })
					self:solido(q, self:en(q, x, 7), V(9.8, 12, 28.4))
					if clase == "rampa" then
						self:pon("rampa", q - 4.05, x, 0.6, 0, 1).CanCollide = false
						Kit.pieza({ Clase = "WedgePart", Name = "Solido", Size = V(9.4, 12.6, 22), CFrame = self:en(q - 4.05 - 3.14, x, 6.7) * CFrame.Angles(0, math.pi, 0), Transparency = 1, CastShadow = false, Parent = self:sec(q - 7) })
					end
				elseif clase == "barrera" then
					if azar:NextNumber() < 0.62 then
						self:pon("barreraTren", p + 4, x, 0.6, 0, 1)
						self:solido(p + 4, self:en(p + 4, x, 3), V(11, 5, 1))
					else
						self:pon("portonTren", p + 4, x, 0.4, 0, 1)
						self:solido(p + 4, self:en(p + 4, x, 9), V(11.6, 12, 1))
					end
				end
			end
		end
		p += 11
	end

	-- ───── Decorado
	for _, s in { -1, 1 } do
		for k = 0, 6 do
			self:pon("estacion", 6 + k * 12.6, s * 44, -2.4, if s > 0 then 0 else math.pi, 1, nil, if k % 2 == 0 then 1 else 2)
		end
		for k = 0, 7 do
			self:pon(({ "edificioA", "edificioC", "edificioB" })[1 + (k + (if s > 0 then 1 else 0)) % 3], k * 11, s * 88, -6, 0, V(1, azar:NextNumber(0.7, 1.3), 1), { Color = ({ C(255, 224, 206), C(208, 228, 255), C(255, 242, 206), C(222, 242, 222) })[1 + k % 4] }, if k % 2 == 0 then 1 else 2)
		end
		for q = 25, 395, 25 do
			if q < 98 or q > 304 then
				self:pon("senalTren", q, s * 34.5, -1.5, if s > 0 then 0 else 0, 1, nil, 2)
			end
		end
	end
	for q = 104, 198, 8 do
		self:pon("caballete", q, 0, -1.8, 0, V(0.92, 1, 1.4))
	end
	for q = 100, 200, 5 do
		for _, s in { -1, 1 } do
			self:pon("valla", q, s * 32, 0, math.pi / 2, V(2.35, 1, 1), nil, 1)
			self:solido(q, self:en(q, s * 32.4, 5), V(1, 12, 18))
		end
	end
	for k = 0, 5 do
		for _, s in { -1, 1 } do
			self:pon("mesa", 106 + k * 17 + (if s > 0 then 6 else 0), s * azar:NextNumber(104, 128), -30, azar:NextNumber(0, 6), azar:NextNumber(1.3, 2.1), { CastShadow = false }, if k % 2 == 0 then 1 else 2)
			self:pon("cactus", 102 + k * 17, s * azar:NextNumber(86, 94), -4, k, 1.5, nil, 3)
		end
	end
	for q = 206, 298, paso do
		Kit.malla("tunel", self:tramo(q, q + paso) * CFrame.new(0, -1, 0), V(0.82, 1.02, 1.05), { Color = C(150, 130, 200), Parent = self:sec(q) })
	end
	for q = 208, 298, 5 do
		for _, s in { -1, 1 } do
			local color = ({ C(110, 240, 255), C(220, 130, 255), C(120, 255, 180), C(255, 150, 220) })[azar:NextInteger(1, 4)]
			local m = self:pon("cristales", q + azar:NextNumber(-1, 1), s * azar:NextNumber(34, 36), -1, azar:NextNumber(0, 6), azar:NextNumber(0.9, 1.9), { Color = color, Material = M.Neon, CastShadow = false }, if q % 10 == 8 then 1 else 2)
			if q % 20 == 8 then
				local l = Instance.new("PointLight")
				l.Color, l.Range, l.Brightness = color, 40, 1.6
				l.Parent = m
			end
		end
		if q % 15 == 8 then
			-- Cristales colgando del techo.
			local m = Kit.malla("cristales", self:en(q, azar:NextNumber(-20, 20), 31) * CFrame.Angles(math.pi, q, 0), azar:NextNumber(0.9, 1.5), { Color = C(170, 220, 255), Material = M.Neon, Parent = self:sec(q) })
			Calidad.adorno(m, 2)
		end
	end
	for k = 0, 24 do
		local q = 306 + k * 3.9
		for _, s in { -1, 1 } do
			local x = s * azar:NextNumber(42, 90)
			local pos = self:en(q, x).Position
			local h = self:suelo(pos)
			Kit.malla(if k % 6 == 5 then "casa" elseif k % 5 == 4 then "rocas" else "pinoNieve", CFrame.new(pos.X, h - 0.6, pos.Z) * CFrame.Angles(0, k, 0), azar:NextNumber(0.9, 1.6), { CastShadow = true, Parent = self:sec(q) }):SetAttribute("n", k)
		end
	end
	for k = 1, 8 do
		Calidad.adorno(Kit.malla("nube", self:en(k * 48, (if k % 2 == 0 then 1 else -1) * 200, 110 + k % 3 * 20), 3.4 + k % 3, { Parent = self:sec(k * 48) }), 2)
	end
	self:arcoMeta(58)
end

-- ───── Trenes en marcha
function R:aviso(via: number)
	-- Luz roja a lo largo de la vía antes de que llegue.
	local l = {}
	for k = -2, 11 do
		local cf, largo = self:tramo(self.paso + k * 5, self.paso + k * 5 + 5)
		local z = Fx.pieza({ Size = V(9.6, 0.1, largo), CFrame = cf * CFrame.new(VIAS[via], 1.35, 0), Color = C(255, 50, 60), Material = M.Neon, Transparency = 0.45 })
		Fx.tween(z, 0.28, { Transparency = 0.85 }, Enum.EasingStyle.Sine)
		table.insert(l, z)
	end
	task.spawn(function()
		for i = 1, 5 do
			for _, z in l do
				z.Transparency = if i % 2 == 0 then 0.45 else 0.85
			end
			task.wait(0.3)
		end
		for _, z in l do
			z:Destroy()
		end
	end)
end
function R:lanzar(via: number, o: any)
	if #self.trenes >= 5 then
		return
	end
	local g = Fx.partida
	self:aviso(via)
	Fx.sonido("silbato", nil, 0.9 + math.random() * 0.25)
	task.delay(1.1, function()
		if not self.viva or g ~= Fx.partida then
			return
		end
		local color = o.color or COLORES[math.random(#COLORES)]
		local n = if Calidad.nivel == 1 then 2 else 3
		local t = { via = via, p = self.paso + 88, v = o.v or 25, piezas = {}, largo = 0, nombre = o.nombre }
		for i = 1, n do
			local nombre = if i == 1 then "locomotora" else (if o.carga then "vagonCarga" else "vagon")
			local m = Fx.malla(nombre, CFrame.new(), 1, { Color = color, CastShadow = Calidad.nivel == 3 })
			t.piezas[i] = { m = m, c = Kit.centro(nombre, 1), d = (i - 1) * 8.5 }
		end
		t.largo = (n - 1) * 8.5
		local faro = Instance.new("SpotLight")
		faro.Face, faro.Range, faro.Angle, faro.Brightness, faro.Color = Enum.NormalId.Front, 60, 50, 5, C(255, 246, 210)
		faro.Parent = t.piezas[1].m
		Kit.emisor(t.piezas[1].m, { tex = "humo", color = C(240, 240, 250), tam = { 3, 9 }, transp = { 0.5, 1 }, vida = { 0.8, 1.2 }, vel = { 6, 12 }, abre = 30, rate = 12, dir = Enum.NormalId.Top })
		if o.nombre then
			Kit.cartel(t.piezas[1].m, o.nombre, { ancho = 18, alto = 4, y = 10, fuente = Enum.Font.FredokaOne, lejos = 320, color = C(255, 236, 120) })
		end
		table.insert(self.trenes, t)
	end)
end

function R:tic(dt: number, r: BasePart)
	local paso = self.paso
	if not self.ganando and paso < self.TOTAL - 40 then
		for via, s in self.sigTren do
			s -= dt
			if s <= 0 then
				s = 6.4 - paso / self.TOTAL * 2.4 + math.random() * 2.4
				self:lanzar(via, { carga = math.random() < 0.4 })
			end
			self.sigTren[via] = s
		end
	end
	local fuerte = Efectos.activo("gigante") or Efectos.activo("aura")
	for i = #self.trenes, 1, -1 do
		local t = self.trenes[i]
		t.p -= t.v * dt
		if t.p + t.largo < paso - 40 or t.p + t.largo < -14 then
			for _, x in t.piezas do
				x.m:Destroy()
			end
			table.remove(self.trenes, i)
			continue
		end
		for k, x in t.piezas do
			local p = t.p + x.d
			local a, b = self.lugar(p), self.lugar(p - 1)
			local cf = CFrame.lookAt(a, b) * CFrame.new(-VIAS[t.via], 1.1, 0)
			x.m.CFrame = cf * x.c
			local q = cf:PointToObjectSpace(r.Position)
			if math.abs(q.Z) < 15.5 and math.abs(q.X) < 6 and q.Y < 14.5 and q.Y > -3 then
				if fuerte and k == 1 then
					self:golpe(cf.Position, 40)
				end
				self:arrollar(cf.Position + V(0, 2, 0), cf.LookVector, t.v * 3.5 * 1.15, if t.nombre then "¡El tren de " .. t.nombre .. " te arrolló!" else "¡Te arrolló el tren!")
			elseif k == 1 and math.abs(q.Z) < 16 and math.abs(q.X) < 14 and not t.zum then
				t.zum = true
				Fx.sonido("pasa", nil, 0.6)
				require(script.Parent.Cine).sacudir(0.6)
			end
		end
	end
end

function R:propia(ev: any): boolean
	if ev.a == "rival" then
		local g = Fx.partida
		task.spawn(function()
			for i = 1, ev.n do
				local r = Fx.raiz()
				if not self.viva or g ~= Fx.partida or not r then
					return
				end
				local x = self:en(self.paso):PointToObjectSpace(r.Position).X
				local via = if (x < 0) == (i % 2 == 1) then 2 else 4
				self:lanzar(via, { nombre = ev.by, v = 31, color = COLORES[1 + i % #COLORES] })
				task.wait(1.6)
			end
		end)
		return true
	end
	return false
end

return R
