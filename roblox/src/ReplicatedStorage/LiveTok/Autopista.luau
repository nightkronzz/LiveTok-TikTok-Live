--!nonstrict
-- «Autopista»: corre 400 metros entre el tráfico. Ciudad, puente colgante, túnel de neón y desierto.
-- Los carriles de la izquierda vienen de frente; los de la derecha te adelantan. Los rivales son coches con el nombre del espectador.
local Fx = require(script.Parent:WaitForChild("Fx"))
local Kit = require(script.Parent:WaitForChild("Kit"))
local Calidad = require(script.Parent:WaitForChild("Calidad"))
local Efectos = require(script.Parent:WaitForChild("Efectos"))
local Ruta = require(script.Parent:WaitForChild("Ruta"))
local V, C, M = Vector3.new, Color3.fromRGB, Enum.Material

local A = Ruta.heredar()
A.nombre = "autopista"
A.TOTAL, A.CONTROL, A.UNI = 400, 50, "m"
A.META = "¡CRUZASTE LA AUTOPISTA!"
A.ORIGEN = V(3000, 0, 3000)
A.LARGO = 3.5 -- studs por metro
A.AGUA = 4
A.VEL = 21
A.ANCHO = 60
A.RMETA = 24
local O = A.ORIGEN
A.ZONAS = {
	{ hasta = 100, nombre = "Ciudad", cielo = C(196, 224, 255), hora = 14, bruma = 1.1 },
	{ hasta = 200, nombre = "Puente del Mar", cielo = C(255, 206, 170), hora = 17.2, bruma = 1.8, aire = { tex = "humo", color = Color3.new(1, 1, 1), tam = { 5, 9 }, transp = { 1, 0.86, 1 }, vida = { 3, 5 }, vel = { 2, 6 }, abre = 180, rate = 3 } },
	{ hasta = 300, nombre = "Túnel de Neón", cielo = C(130, 90, 220), hora = 0.4, bruma = 0.6, aire = { tex = "destello", color = { C(120, 240, 255), C(255, 110, 230) }, tam = { 0, 0.7, 0 }, vida = { 1, 2 }, vel = 2, abre = 180, rate = 22, luz = 1 } },
	{ hasta = 401, nombre = "Desierto", cielo = C(255, 176, 120), hora = 17.6, bruma = 2.2, aire = { tex = "polvo", color = C(255, 214, 160), tam = { 3, 8 }, transp = { 1, 0.8, 1 }, vida = { 2, 4 }, vel = { 4, 9 }, abre = 180, acel = V(5, 0, 0), rate = 8, giro = 30 } },
}
local function suave(a: number, b: number, x: number): number
	local t = math.clamp((x - a) / (b - a), 0, 1)
	return t * t * (3 - 2 * t)
end
local function curva(p: number): number
	return math.sin(p / 58) * 46
end
function A.lugar(p: number): Vector3
	return O + V(curva(p), 20 + 15 * suave(96, 140, p) * (1 - suave(156, 204, p)), -p * 3.5)
end

local CARRILES = { -32.5, -19.5, -6.5, 6.5, 19.5, 32.5 }
-- nombre = largo, ancho, alto (medios), se puede teñir, peso
local TIPOS = {
	{ "coche", 7.4, 3.3, 5.4, true, 5 }, { "deportivo", 7.7, 3.5, 4.4, true, 3 }, { "taxi", 7.4, 3.3, 6, false, 2 }, { "camioneta", 8.4, 3.7, 7, true, 3 },
	{ "patrulla", 7.4, 3.3, 6, false, 1 }, { "ambulancia", 8.6, 3.9, 9, false, 1 }, { "autobus", 12.6, 4.1, 10.8, true, 1 }, { "camion", 14, 4.4, 12, true, 2 },
}
local PINTURA = { C(255, 92, 92), C(76, 158, 255), C(255, 200, 60), C(110, 220, 130), C(190, 120, 255), C(255, 140, 70), C(245, 248, 255), C(64, 74, 104), C(90, 220, 220) }
local PASTEL = { C(255, 214, 196), C(200, 224, 255), C(255, 240, 200), C(214, 240, 214), C(232, 214, 255), C(255, 220, 232), C(240, 244, 255) }

function A.nuevo(ctx: any)
	return Ruta.crear(A, ctx)
end

function A:construir()
	self.trafico, self.sig = {}, 0
	local azar = Random.new(31)
	-- ───── Suelo: ciudad plana, mar bajo el puente, montaña junto al túnel y dunas.
	local function cerca(x: number, z: number): (number, number)
		local p = -z / 3.5
		return math.abs(x - curva(p)), p
	end
	local function altura(x: number, z: number): number
		local d, p = cerca(x, z)
		local borde = suave(150, 118, d)
		local mar = suave(92, 106, p) * (1 - suave(190, 204, p))
		local h = 17.6 * borde - 14 * (1 - borde)
		h = h * (1 - mar) - 16 * mar
		if p > 196 and p < 312 then
			-- Montaña a los dos lados del túnel.
			local k = suave(198, 214, p) * (1 - suave(296, 312, p))
			h += k * suave(50, 74, d) * (58 + math.noise(x / 26, z / 26, 3) * 34) * suave(150, 104, d)
		elseif p > 312 then
			h += suave(50, 90, d) * math.max(0, 4 + math.noise(x / 40, z / 40, 8) * 16) * borde
		end
		-- Bajo el asfalto el suelo queda hundido para que nunca lo atraviese.
		h -= 7 * suave(48, 41, d)
		if p < -14 or p > 420 then
			h -= math.min(40, math.max(-14 - p, p - 420) * 2)
		end
		return h
	end
	self:terreno(128, -1536, -20, 108, altura, function(x, z, h, y)
		local d, p = cerca(x, z)
		if p > 304 then
			return if h > 24 then M.Sandstone else M.Sand
		elseif p > 192 then
			return if h > 66 then M.Snow elseif d > 56 then M.Rock else M.Ground
		elseif h < 9 then
			return M.Sand
		end
		return if d < 58 then M.Pavement elseif d < 104 then M.Grass else M.LeafyGrass
	end)

	-- ───── Calzada
	local paso = 20 / 3.5
	local i = 0
	local p = -12
	while p < 410 do
		local cf = self:tramo(p, p + paso)
		Kit.malla("carretera", cf * CFrame.new(0, (i % 2) * 0.03, 0), 1, { CanCollide = false, CanQuery = false, Parent = self:sec(p) })
		-- Suelo liso que se pisa y barandas que no dejan salirse.
		self:solido(p, cf * CFrame.new(0, -1.5, 0), V(86, 3, 20.8))
		for _, s in { -1, 1 } do
			self:solido(p, cf * CFrame.new(s * 42, 6, 0), V(1.8, 16, 20.8))
		end
		i += 1
		p += paso
	end
	self:solido(0, self:en(-9) * CFrame.new(0, 7, 0), V(86, 18, 2))
	for _, x in { -30, -18, -6, 6, 18, 30 } do
		self:pon("barreraVial", -8, x, 0, 0, 1)
	end
	for _, x in { -36, -24, -12, 0, 12, 24, 36 } do
		self:pon("cono", -6, x, 0, 0, 0.8, nil, 2)
	end

	-- Pórticos: punto de control cada 50 metros.
	for q = 0, 350, 50 do
		if q < 200 or q > 290 or q == 250 then
			local cf = self:en(q)
			if q ~= 250 then
				self:pon("portico", q, 0, 0, 0, 1)
			end
			local t = Kit.humo({ Size = V(30, 6.4, 0.4), CFrame = cf * CFrame.new(0, 22.4, if q == 250 then 0 else 2.6), Transparency = 0, Color = C(28, 122, 78), Parent = self:sec(q) })
			-- El cartel mira hacia el jugador que llega.
			t.CFrame = t.CFrame * CFrame.Angles(0, math.pi, 0)
			Kit.rotulo(t, if q == 0 then "SALIDA · 400 m" else q .. " m", C(255, 255, 255))
		end
		for k = -10, 10 do
			Kit.humo({ Size = V(2.4, 0.1, 9), CFrame = self:en(q) * CFrame.new(k * 3.9, 0.12, 0), Color = C(255, 255, 255), Transparency = 0.1, Parent = self:sec(q) })
		end
	end

	-- ───── Ciudad
	for k = 0, 11 do
		for _, s in { -1, 1 } do
			local n = ({ "edificioA", "edificioB", "edificioC" })[1 + (k * 2 + (if s > 0 then 1 else 0)) % 3]
			local q = -14 + k * 9.6
			if q < 92 then
				self:pon(n, q, s * azar:NextNumber(70, 76), -2.6, azar:NextInteger(0, 3) * math.pi / 2, V(1, azar:NextNumber(0.75, 1.25), 1), { Color = PASTEL[azar:NextInteger(1, #PASTEL)] })
			end
			if q < 80 then
				self:pon(({ "edificioB", "edificioC", "edificioA" })[1 + (k + (if s > 0 then 2 else 0)) % 3], q + 4, s * azar:NextNumber(106, 114), -4, 0, V(1.05, azar:NextNumber(1.1, 1.7), 1.05), { Color = PASTEL[azar:NextInteger(1, #PASTEL)]:Lerp(C(170, 190, 230), 0.35), CastShadow = false }, 2)
			end
		end
	end
	for q = 4, 92, 8 do
		for _, s in { -1, 1 } do
			self:pon(if q % 16 == 4 then "arbol" else "arbusto", q, s * 52, -2.4, q, if q % 16 == 4 then 0.95 else 1.1, nil, 2)
		end
	end
	for q = 12, 396, 16 do
		if q < 198 or q > 304 then
			local s = if q % 32 == 12 then 1 else -1
			-- El brazo del farol apunta hacia la calzada.
			self:pon("farolVial", q, s * 44.6, -0.5, if s > 0 then 0 else math.pi, 1, nil, if q % 32 == 12 then 1 else 2)
		end
	end

	-- ───── Puente colgante
	local function barra(p0: number, a: Vector3, b: Vector3, g: number, color: Color3)
		Kit.humo({ Size = V(g, g, (b - a).Magnitude), CFrame = CFrame.lookAt((a + b) / 2, b), Color = color, Parent = self:sec(p0) })
	end
	local TORRES = { 122, 178 }
	for _, q in TORRES do
		self:pon("puenteTorre", q, 0, 0, 0, 1)
	end
	for _, s in { -1, 1 } do
		local ant, antP = nil, 0
		for q = 98, 202, 4 do
			-- Catenaria: sube hasta las torres y cuelga entre ellas.
			local y
			if q <= 122 then
				y = 4 + (q - 98) / 24 * 78
			elseif q >= 178 then
				y = 4 + (202 - q) / 24 * 78
			else
				y = 14 + ((q - 150) / 28) ^ 2 * 68
			end
			local c = (self:en(q, s * 48, y)).Position
			if ant then
				barra(antP, ant, c, 1.3, C(255, 150, 120))
			end
			local suelo = (self:en(q, s * 44, 0)).Position
			if y > 8 then
				barra(q, V(suelo.X, suelo.Y, suelo.Z), c, 0.4, C(255, 214, 200))
			end
			ant, antP = c, q
		end
	end
	for k = 0, 6 do
		self:pon("puenteTorre", 104 + k * 15, 0, -66, 0, V(0.86, 0.6, 1), { CastShadow = false }, 2)
	end

	-- ───── Túnel de neón
	for q = 200, 298, paso do
		local cf = self:tramo(q, q + paso)
		Kit.malla("tunel", cf * CFrame.new(0, -1, 0), V(1, 1, 1.05), { Parent = self:sec(q) })
	end
	local anillos = {}
	for k = 0, 24 do
		local q = 200 + k * 4
		local a = Kit.malla("tunelLuz", self:en(q, 0, -0.6), 1, { Material = M.Neon, Color = Color3.fromHSV(k / 24, 0.7, 1), Parent = self:sec(q) })
		if k % 2 == 1 then
			Calidad.adorno(a, 2)
		end
		table.insert(anillos, { a, k })
	end
	self:movil(250, function(t)
		if t - (self.tinta or 0) > 0.08 then
			self.tinta = t
			for _, x in anillos do
				x[1].Color = Color3.fromHSV((x[2] / 24 + t * 0.12) % 1, 0.72, 1)
			end
		end
	end).lejos = true
	for _, q in { 199.5, 300.5 } do
		self:pon("rocas", q, -56, 0, 1, 3, nil, 2)
		self:pon("rocas", q, 56, 0, 4, 3, nil, 2)
	end

	-- ───── Desierto
	for k = 0, 9 do
		for _, s in { -1, 1 } do
			local q = 306 + k * 10 + azar:NextNumber(-2, 2)
			self:pon("mesa", q, s * azar:NextNumber(92, 112), -6, azar:NextNumber(0, 6), azar:NextNumber(0.7, 1.35), { CastShadow = false }, if k % 2 == 0 then 1 else 2)
			self:pon("cactus", q + 3, s * azar:NextNumber(50, 62), -2.8, azar:NextNumber(0, 6), azar:NextNumber(0.9, 1.5), nil, 1)
			self:pon("rocas", q + 6, s * azar:NextNumber(50, 66), -2.6, azar:NextNumber(0, 6), azar:NextNumber(0.6, 1.1), { Color = C(232, 160, 116) }, 3)
		end
	end
	for k = 1, 8 do
		local a = Kit.malla("nube", self:en(k * 48, (if k % 2 == 0 then 1 else -1) * 190, 110 + k % 3 * 20), 3.4 + k % 3, { Parent = self:sec(k * 48) })
		Calidad.adorno(a, 2)
	end
	self:arcoMeta(78)
end

-- ───── Tráfico
function A:nuevoCoche(o: any): any
	local tope = ({ 14, 22, 30 })[Calidad.nivel]
	if #self.trafico >= tope + (if o.nombre then 8 else 0) then
		return nil
	end
	local tipo = o.tipo
	if not tipo then
		local s = math.random(1, 18)
		for _, x in TIPOS do
			s -= x[6]
			if s <= 0 then
				tipo = x
				break
			end
		end
	end
	tipo = tipo or TIPOS[1]
	-- Que no salga encima de otro del mismo carril.
	for _, c in self.trafico do
		if c.carril == o.carril and math.abs(c.p - o.p) < 11 then
			return nil
		end
	end
	local m = Fx.malla(tipo[1], CFrame.new(), 1, { CastShadow = Calidad.nivel == 3, Color = if tipo[5] then (o.color or PINTURA[math.random(#PINTURA)]) else Color3.new(1, 1, 1) })
	if o.nombre then
		Kit.cartel(m, o.nombre, { ancho = 14, alto = 3.2, y = tipo[4] / 2 + 3.4, fuente = Enum.Font.FredokaOne, lejos = 260, color = C(255, 236, 120) })
		Kit.emisor(m, { tex = "llama", color = Color3.new(1, 1, 1), tam = { 2.4, 0.4 }, vida = { 0.2, 0.4 }, vel = { 14, 22 }, abre = 12, rate = 30, luz = 0.9, dir = Enum.NormalId.Back })
	end
	-- Algunos pisan la línea del centro o el borde: no hay sitio donde quedarse quieto.
	local x = CARRILES[o.carril]
	if not o.nombre and math.random() < 0.34 then
		if o.carril == 3 or o.carril == 4 then
			x *= 0.18
		elseif o.carril == 1 or o.carril == 6 then
			x *= 1.09
		end
	end
	local c = { m = m, p = o.p, carril = o.carril, x = x, fase = math.random() * 6, frente = o.carril <= 3, v = o.v, t = tipo, centro = Kit.centro(tipo[1], 1), nombre = o.nombre, pito = false }
	table.insert(self.trafico, c)
	return c
end

function A:tic(dt: number, r: BasePart)
	local paso = self.paso
	-- Más tráfico cuanto más avanzas.
	self.sig -= dt
	if self.sig <= 0 and not self.ganando then
		self.sig = (0.72 - paso / self.TOTAL * 0.34) * (if Calidad.nivel == 1 then 1.5 else 1)
		local carril = math.random(1, 6)
		if carril <= 3 then
			local p = paso + math.random(64, 84)
			if p < self.TOTAL - 8 then
				self:nuevoCoche({ carril = carril, p = p, v = 11 + math.random() * 8 })
			end
		elseif paso < self.TOTAL - 30 then
			self:nuevoCoche({ carril = carril, p = paso - math.random(34, 46), v = 13 + math.random() * 7 })
		end
	end
	local gigante = Efectos.activo("gigante") or Efectos.activo("aura")
	local lento = if Efectos.activo("ventisca") then 0.6 else 1
	local yo = r.Position
	for i = #self.trafico, 1, -1 do
		local c = self.trafico[i]
		-- No chocan entre ellos: frenan detrás del de delante.
		local v = c.v
		if not c.nombre then
			for _, o in self.trafico do
				if o ~= c and o.carril == c.carril and o.v < v then
					local hueco = if c.frente then c.p - o.p else o.p - c.p
					if hueco > 0 and hueco < 10 then
						v = o.v
						if hueco < 6 then
							v *= 0.8
						end
					end
				end
			end
		end
		c.p += (if c.frente then -1 else 1) * v * lento * dt
		if c.p < paso - 52 or c.p > paso + 92 or c.p < -8 or c.p > self.TOTAL - 5 then
			if c.p > self.TOTAL - 5 and math.abs(c.p - paso) < 60 then
				Kit.rafaga(c.m.Position, { tex = "humo", n = 8, tam = { 3, 8 }, transp = { 0.3, 1 }, vida = 0.7, vel = 8, abre = 180 })
			end
			c.m:Destroy()
			table.remove(self.trafico, i)
			continue
		end
		local a, b = self.lugar(c.p), self.lugar(c.p + (if c.frente then -0.6 else 0.6))
		local x = c.x + math.sin(os.clock() * 1.1 + c.fase) * 0.9
		local cf = CFrame.lookAt(a, b) * CFrame.new(if c.frente then -x else x, 0, 0)
		c.m.CFrame = cf * c.centro
		local q = cf:PointToObjectSpace(yo)
		local dz, dx = math.abs(q.Z), math.abs(q.X)
		if dz < 46 and dx < 6 and q.Z < 0 and not c.pito then
			c.pito = true
			Fx.sonido(if c.t[2] > 12 then "bocina" else (if math.random() < 0.5 then "claxon" else "claxon2"), nil, 0.9 + math.random() * 0.25)
		end
		if dz < c.t[2] + 1 and dx < c.t[3] + 1.1 and q.Y < c.t[4] + 2.6 and q.Y > -2 then
			if gigante then
				-- Gigante o con aura: el que vuela es el coche.
				Fx.impacto(cf.Position + V(0, 3, 0), 5, C(255, 170, 70))
				c.m.Anchored = false
				c.m.AssemblyLinearVelocity = V(math.random(-40, 40), 90, math.random(-40, 40))
				c.m.AssemblyAngularVelocity = V(8, 6, 9)
				game:GetService("Debris"):AddItem(c.m, 2.5)
				table.remove(self.trafico, i)
				continue
			end
			self:arrollar(cf.Position, cf.LookVector, v * 3.5 * 1.25, if c.nombre then "¡" .. c.nombre .. " te atropelló!" else "¡Te atropellaron!")
		elseif dz < c.t[2] and dx < 9 and not c.zum then
			c.zum = true
			Fx.sonido("pasa", nil, 0.85 + math.random() * 0.3)
		end
	end
end

function A:propia(ev: any): boolean
	if ev.a == "rival" then
		-- Coches rápidos con el nombre del espectador, directo a tu carril.
		local g = Fx.partida
		task.spawn(function()
			for i = 1, ev.n do
				local r = Fx.raiz()
				if not self.viva or g ~= Fx.partida or not r then
					return
				end
				local x = self:en(self.paso):PointToObjectSpace(r.Position).X
				local mejor, d = 1, 1e9
				for k, cx in CARRILES do
					if math.abs(cx - x) < d then
						mejor, d = k, math.abs(cx - x)
					end
				end
				local carril = if i % 2 == 1 then mejor else math.random(1, 6)
				local frente = carril <= 3
				local tipo = TIPOS[({ 2, 8, 2, 7, 1 })[1 + (i - 1) % 5]]
				self:nuevoCoche({ carril = carril, p = self.paso + (if frente then 66 else -32), v = if frente then 24 else 26, nombre = ev.by, tipo = tipo, color = PINTURA[1 + i % 6] })
				task.wait(0.55)
			end
		end)
		return true
	end
	return false
end

return A
