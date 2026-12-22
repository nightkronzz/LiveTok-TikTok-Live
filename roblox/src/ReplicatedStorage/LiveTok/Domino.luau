--!nonstrict
-- «Dominó»: corre por la espiral de una mesa gigante; las fichas se ponen solas a tu paso. Con las 250 en pie, ganas.
-- Cualquier golpe las tira en cadena hasta el siguiente tope dorado. Al ganar cae la espiral entera.
local Fx = require(script.Parent:WaitForChild("Fx"))
local Kit = require(script.Parent:WaitForChild("Kit"))
local Calidad = require(script.Parent:WaitForChild("Calidad"))
local Cine = require(script.Parent:WaitForChild("Cine"))
local Efectos = require(script.Parent:WaitForChild("Efectos"))
local Meta = require(script.Parent:WaitForChild("Meta"))
local Aguante = require(script.Parent:WaitForChild("Aguante"))
local V, C, M = Vector3.new, Color3.fromRGB, Enum.Material

local D = setmetatable({}, { __index = Aguante })
D.__index = D
D.nombre = "domino"
D.TOTAL = 250
D.META = "¡DOMINÓ PERFECTO!"
D.ORIGEN = V(0, 0, 6200)
local MESA = 70 -- altura de la mesa
D.AGUA = MESA - 16
D.PENA = 0
local O = D.ORIGEN + V(0, MESA, 0)
local LADO = 252
local TRAMO = 25 -- fichas entre topes dorados
local R0, VUELTA = 104, 28

-- ───── Sitio de cada ficha a lo largo de la espiral
local SITIOS: { CFrame } = {}
local TOPES: { CFrame } = {}
do
	local ang = math.pi * 0.5
	local function punto(a: number): Vector3
		local r = R0 - VUELTA * (a - math.pi * 0.5) / (math.pi * 2)
		return V(math.cos(a) * r, 0, math.sin(a) * r)
	end
	local function avanza(d: number)
		local r = punto(ang).Magnitude
		ang += d / math.max(12, r)
	end
	for i = 1, D.TOTAL do
		local p = punto(ang)
		SITIOS[i] = CFrame.lookAt(p, punto(ang + 0.02))
		if i % TRAMO == 0 and i < D.TOTAL then
			avanza(4.6)
			local q = punto(ang)
			table.insert(TOPES, CFrame.lookAt(q, punto(ang + 0.02)))
			avanza(4.6)
		else
			avanza(4.5)
		end
	end
end

function D.nuevo(ctx: any)
	return Aguante.crear(D, ctx)
end

function D:cuenta(): boolean
	return false
end
function D:primera(): number
	for i = 1, self.TOTAL do
		if self.fichas[i].e == 0 then
			return i
		end
	end
	return self.TOTAL
end
function D:salida(): CFrame
	local s = SITIOS[self:primera()]
	return CFrame.new(O) * s * CFrame.new(0, 3.6, 7)
end

-- ───── Cuarto y mesa
function D:construir()
	Fx.cielo(C(206, 228, 255), 13.2, 0.6)
	Efectos.vel = 20
	local f = self.carpeta
	local azar = Random.new(21)
	local function caja(tam: Vector3, pos: Vector3, color: Color3, mat: any?, props: any?): Part
		props = props or {}
		props.Size, props.CFrame, props.Color, props.Material, props.Parent = tam, CFrame.new(D.ORIGEN + pos), color, mat or M.SmoothPlastic, f
		return Kit.humo(props)
	end
	-- Suelo, alfombra y paredes
	caja(V(720, 4, 720), V(0, -2, 0), C(196, 142, 96), M.WoodPlanks)
	for i, d in { { 420, C(120, 96, 200) }, { 380, C(246, 236, 255) }, { 340, C(255, 150, 180) } } do
		Kit.humo({ Shape = Enum.PartType.Cylinder, Size = V(1, d[1], d[1]), CFrame = CFrame.new(D.ORIGEN + V(0, i * 0.4, 0)) * CFrame.Angles(0, 0, math.rad(90)), Color = d[2], Material = M.Fabric, Parent = f })
	end
	for i, d in { V(0, 0, -1), V(0, 0, 1), V(-1, 0, 0), V(1, 0, 0) } do
		local giro = CFrame.lookAt(D.ORIGEN + d * 350 + V(0, 150, 0), D.ORIGEN + V(0, 150, 0))
		Kit.humo({ Size = V(706, 300, 6), CFrame = giro, Color = if i <= 2 then C(150, 196, 236) else C(170, 208, 240), Parent = f })
		Kit.humo({ Size = V(706, 60, 9), CFrame = giro * CFrame.new(0, -120, 0), Color = C(244, 240, 255), Parent = f })
		Kit.humo({ Size = V(706, 5, 12), CFrame = giro * CFrame.new(0, -88, 0), Color = C(255, 206, 90), Parent = f })
		if i == 1 or i == 3 then
			-- Ventana grande con marco
			for _, k in { -110, 110 } do
				Kit.humo({ Size = V(130, 150, 8), CFrame = giro * CFrame.new(k, 20, 0), Color = C(255, 255, 255), Parent = f })
				Kit.humo({ Size = V(116, 136, 9), CFrame = giro * CFrame.new(k, 20, 0), Color = C(180, 230, 255), Material = M.Neon, Transparency = 0.15, Parent = f })
				Kit.humo({ Size = V(5, 136, 10), CFrame = giro * CFrame.new(k, 20, 0), Color = C(255, 255, 255), Parent = f })
				Kit.humo({ Size = V(116, 5, 10), CFrame = giro * CFrame.new(k, 20, 0), Color = C(255, 255, 255), Parent = f })
			end
		else
			-- Estante con libros, cubos y trofeos
			Kit.humo({ Size = V(420, 7, 40), CFrame = giro * CFrame.new(0, -10, -20), Color = C(180, 120, 76), Material = M.Wood, Parent = f })
			for k = 0, 9 do
				local n = ({ "libro", "cubo", "trofeo", "libro", "trenJuguete" })[k % 5 + 1]
				local e = ({ libro = 1.6, cubo = 3, trofeo = 2, trenJuguete = 2.4 })[n]
				local g = if n == "libro" then CFrame.Angles(0, 0, math.rad(90)) * CFrame.new(18, 0, 0) else CFrame.Angles(0, math.pi, 0)
				Calidad.adorno(Kit.malla(n, giro * CFrame.new(-185 + k * 41, -6, -20) * g, e, { Color = if n == "libro" or n == "cubo" then Color3.fromHSV(k / 10, 0.55, 0.95) else Color3.new(1, 1, 1), Parent = f }), 2)
			end
			for k = -1, 1 do
				-- Estrellas y lunas pintadas
				Kit.humo({ Shape = Enum.PartType.Ball, Size = V(26, 26, 6), CFrame = giro * CFrame.new(k * 150, 90 + math.abs(k) * 16, -3), Color = C(255, 226, 120), Parent = f })
			end
		end
	end
	-- Mesa
	local t = Kit.pieza({ Name = "Solido", Size = V(LADO, 8, LADO), CFrame = CFrame.new(O - V(0, 4, 0)), Color = C(120, 84, 160), Parent = f })
	t.Material = M.SmoothPlastic
	Kit.pieza({ Name = "Solido", Size = V(LADO + 8, 5, LADO + 8), CFrame = CFrame.new(O - V(0, 4.4, 0)), Color = C(255, 196, 80), CastShadow = true, Parent = f })
	for _, x in { -1, 1 } do
		for _, z in { -1, 1 } do
			Kit.humo({ Shape = Enum.PartType.Cylinder, Size = V(MESA - 6, 16, 16), CFrame = CFrame.new(O + V(x * 108, -MESA / 2 - 4, z * 108)) * CFrame.Angles(0, 0, math.rad(90)), Color = C(255, 236, 214), Parent = f })
		end
	end
	-- Dibujo de la mesa: círculos suaves bajo la espiral
	for i = 1, 4 do
		local d = 250 - i * 52
		Kit.humo({ Shape = Enum.PartType.Cylinder, Size = V(0.1, d, d), CFrame = CFrame.new(O + V(0, i * 0.03, 0)) * CFrame.Angles(0, 0, math.rad(90)), Color = if i % 2 == 1 then C(138, 98, 184) else C(120, 84, 160), Parent = f })
	end
	-- Juguetes en las esquinas (chocan)
	local function juguete(n: string, x: number, z: number, y: number, giro: number, e: number, color: Color3?, col: Vector3?)
		local cf = CFrame.new(O + V(x, y, z)) * CFrame.Angles(0, giro, 0)
		Kit.malla(n, cf, e, { Color = color or Color3.new(1, 1, 1), CastShadow = true, Parent = f })
		if col then
			Kit.pieza({ Name = "Solido", Size = col, CFrame = cf * CFrame.new(0, col.Y / 2, 0), Transparency = 1, CastShadow = false, Parent = f })
		end
	end
	juguete("libro", -103, -103, 0, 0.7, 1, C(236, 92, 104), V(22, 6, 35))
	juguete("libro", -103, -103, 6, 0.95, 0.9, C(90, 160, 236), V(20, 5.4, 31))
	juguete("taza", -102, -104, 11.4, 2.2, 0.9)
	juguete("cubo", 104, -106, 0, 0.3, 1.5, C(255, 140, 90), V(13, 12, 13))
	juguete("cubo", 90, -112, 0, 0.9, 1.3, C(110, 206, 140), V(11, 10, 11))
	juguete("cubo", 99, -108, 12, 0.6, 1.3, C(255, 206, 80))
	juguete("trenJuguete", 104, 100, 0, -2.3, 1.7, nil, V(13, 18, 23))
	juguete("lapiz", -108, 92, 0, 0, 0.7, nil, V(5, 38, 5))
	juguete("lapiz", -98, 106, 0, 0.6, 0.55, nil, V(4, 30, 4))
	juguete("ficha3", -112, 110, 0, 0.8, 2.6, C(255, 246, 236), V(10, 20, 3))
	juguete("dona", 112, 40, 2, 0, 0.9)
	-- Trofeo en el centro
	Kit.malla("tarima", CFrame.new(O), 0.8, { CastShadow = true, Parent = f })
	self.trofeo = Kit.malla("trofeo", CFrame.new(O + V(0, 2.4, 0)), 0.72, { CastShadow = true, Parent = f })
	Kit.emisor(self.trofeo, { tex = "destello", color = C(255, 230, 130), tam = { 0, 1.4, 0 }, vida = { 0.8, 1.6 }, vel = { 2, 6 }, abre = 180, rate = 10, luz = 1 })

	-- Espiral: camino de colores, topes dorados y fichas guardadas
	self.fichas, self.cae = {}, {}
	for i, s in SITIOS do
		local color = Color3.fromHSV((i / self.TOTAL * 2) % 1, 0.62, 1)
		local cf = CFrame.new(O) * s
		local marca = Kit.humo({ Size = V(6.6, 0.12, 4.6), CFrame = cf * CFrame.new(0, 0.2, 0), Color = color:Lerp(C(80, 56, 120), 0.45), Parent = f })
		local n = "ficha" .. azar:NextInteger(1, 3)
		local m = Kit.malla(n, cf, 1, { Color = color, CastShadow = i % 2 == 0 })
		self.fichas[i] = { cf = cf, m = m, marca = marca, vivo = color, apagado = marca.Color, c = Kit.centro(n, 1), e = 0, t = 0 }
	end
	for k, s in TOPES do
		local cf = CFrame.new(O) * s
		Kit.humo({ Size = V(8, 1, 2.4), CFrame = cf * CFrame.new(0, 0.5, 0), Color = C(255, 206, 70), Material = M.Metal, CastShadow = true, Parent = f })
		local p = Kit.humo({ Size = V(7, 3.4, 1.4), CFrame = cf * CFrame.new(0, 2.4, 0), Color = C(255, 222, 110), CastShadow = true, Parent = f })
		Kit.rotulo(p, tostring(k * TRAMO), C(255, 255, 255))
		Kit.rotulo(p, tostring(k * TRAMO), C(255, 255, 255), Enum.NormalId.Back)
	end
	-- Señal que baila sobre el próximo hueco
	self.guia = Kit.humo({ Shape = Enum.PartType.Cylinder, Size = V(40, 3.4, 3.4), Color = C(255, 240, 140), Material = M.Neon, Transparency = 0.72, Parent = f })
	self.sigPeligro = 14
	Fx.alTocar = function(pos: Vector3, radio: number)
		self:tocar(pos, radio)
	end
end

-- ───── Fichas
function D:marcador()
	local n = 0
	for _, x in self.fichas do
		if x.e == 1 then
			n += 1
		end
	end
	if n ~= self.paso then
		self:puntos(n)
	end
end
function D:puntos(n: number)
	self.paso = math.clamp(n, 0, self.TOTAL)
	self.ctx.progreso(self.paso, self.TOTAL)
	if self.paso >= self.TOTAL and not self.moviendo and not self.ganando then
		Meta.contar(self, function()
			return self.paso >= self.TOTAL
		end, function()
			self:ganar()
		end)
	end
end
function D:poner(i: number, callado: boolean?)
	local x = self.fichas[i]
	if x.e == 1 then
		return
	end
	x.e, x.t = 1, os.clock()
	x.m.CFrame = x.cf * CFrame.new(0, 3, 0) * x.c
	x.m.Transparency = 0
	x.m.Parent = self.carpeta
	x.marca.Color = x.vivo
	table.insert(self.cae, i)
	if not callado then
		Fx.sonido("ficha", nil, 0.9 + (i % TRAMO) * 0.03)
	end
end
-- Tira la ficha i hacia dir (1 = adelante, −1 = atrás). solo = no arrastra a la siguiente.
function D:tumbar(i: number, dir: number, solo: boolean?)
	local x = self.fichas[i]
	if x.e ~= 1 then
		return
	end
	x.e, x.t, x.dir, x.solo, x.paso = 2, os.clock(), dir, solo, false
	x.marca.Color = x.apagado
	local esta = table.find(self.cae, i)
	if not esta then
		table.insert(self.cae, i)
	end
	self.toques = (self.toques or 0) + 1
	if self.toques % 2 == 0 then
		Fx.sonido("ficha", nil, 1.2 + math.random() * 0.5)
	end
end
-- Golpe redondo: tira lo que haya dentro, alejándolo del centro.
function D:tocar(pos: Vector3, radio: number)
	if self.ganando or self.moviendo or math.abs(pos.Y - O.Y) > 14 then
		return
	end
	for i, x in self.fichas do
		if x.e == 1 then
			local d = (x.cf.Position - pos) * V(1, 0, 1)
			if d.Magnitude < radio then
				self:tumbar(i, if d:Dot(x.cf.LookVector) >= 0 then 1 else -1)
			end
		end
	end
end
-- Frente del tsunami
function D:ola(centro: Vector3, dir: Vector3, avance: number)
	for i, x in self.fichas do
		if x.e == 1 then
			local d = (x.cf.Position - centro):Dot(dir) - avance
			if d < 6 and d > -14 then
				self:tumbar(i, if dir:Dot(x.cf.LookVector) >= 0 then 1 else -1)
			end
		end
	end
end
function D:animar()
	local t = os.clock()
	local cambio = false
	for k = #self.cae, 1, -1 do
		local i = self.cae[k]
		local x = self.fichas[i]
		local d = t - x.t
		if x.e == 1 then
			-- Cae en su sitio con un rebotito.
			local y = if d < 0.12 then 3 * (1 - d / 0.12) else math.abs(math.sin((d - 0.12) * 20)) * 0.5 * math.max(0, 1 - (d - 0.12) / 0.2)
			x.m.CFrame = x.cf * CFrame.new(0, y, 0) * x.c
			if d > 0.32 then
				x.m.CFrame = x.cf * x.c
				table.remove(self.cae, k)
			end
			cambio = true
		elseif x.e == 2 then
			local a = math.min(1, d / 0.38)
			local sig = i + x.dir
			local vecina = self.fichas[sig]
			local mismo = vecina and math.ceil(sig / TRAMO) == math.ceil(i / TRAMO) or (self.ganando and vecina)
			local tope = if mismo then 74 else 89
			x.m.CFrame = x.cf * CFrame.new(0, 0, -x.dir * 0.55) * CFrame.Angles(-x.dir * math.rad(tope) * a * a, 0, 0) * CFrame.new(0, 0, x.dir * 0.55) * x.c
			if a > 0.52 and not x.paso then
				x.paso = true
				cambio = true
				if mismo and not x.solo then
					self:tumbar(sig, x.dir)
				end
			end
			if d > 1.7 and not self.ganando then
				x.m.Transparency = math.min(1, (d - 1.7) / 0.4)
				if d > 2.1 then
					x.e = 0
					x.m.Parent = nil
					table.remove(self.cae, k)
				end
			end
		end
	end
	if cambio then
		self:marcador()
	end
end

-- ───── Cada momento
function D:tic(dt: number, r: BasePart)
	local t = os.clock()
	local enMesa = math.abs(r.Position.Y - O.Y - 3) < 9
	-- Poner la ficha más cercana cuando ya te apartaste de su sitio.
	if enMesa and t - (self.puse or 0) > 0.085 then
		local mejor, md = nil, 8.6
		for i, x in self.fichas do
			if x.e == 0 then
				local d = ((x.cf.Position - r.Position) * V(1, 0, 1)).Magnitude
				if d < md and d > 2.6 then
					mejor, md = i, d
				end
			end
		end
		if mejor then
			self.puse = t
			self:poner(mejor)
		end
	end
	-- Objetos sueltos y gelatinas que pasan por encima
	if t - (self.mire or 0) > 0.12 then
		self.mire = t
		for _, o in Fx.carpeta:GetChildren() do
			if o:IsA("BasePart") and (not o.Anchored or o.Name == "slime") and o.Position.Y - O.Y < 7 and o.Position.Y > O.Y - 4 then
				self:tocar(o.Position, 3.4)
			end
		end
	end
	if self.temblor and t < self.temblor and t > (self.sigTemblor or 0) then
		self.sigTemblor = t + 0.45
		self:tumbar(math.random(self.TOTAL), if math.random() < 0.5 then 1 else -1)
	end
	-- Peligros propios del cuarto: pelota y tren de juguete.
	self.sigPeligro -= dt
	if self.sigPeligro <= 0 and self.paso > 20 then
		self.sigPeligro = 15 - self.paso / self.TOTAL * 6
		self:peligro(r)
	end
	local g = self.fichas[self:primera()].cf
	self.guia.Transparency = if self.paso >= self.TOTAL then 1 else 0.72 + math.sin(t * 5) * 0.1
	self.guia.CFrame = CFrame.new(g.Position + V(0, 20, 0)) * CFrame.Angles(0, 0, math.rad(90))
end

function D:peligro(r: BasePart)
	local a = math.random() * math.pi * 2
	local dir = V(math.cos(a), 0, math.sin(a))
	local lado = V(-dir.Z, 0, dir.X)
	local corre = (r.Position - O):Dot(lado) + math.random(-24, 24)
	local desde = O + lado * math.clamp(corre, -84, 84) - dir * 122
	local tren = math.random() < 0.45
	local franja = Fx.pieza({ Size = V(11, 0.1, 244), CFrame = CFrame.lookAt(desde + dir * 122 + V(0, 0.36, 0), desde + dir * 200 + V(0, 0.36, 0)), Color = C(255, 60, 70), Material = M.Neon, Transparency = 0.6 })
	Fx.sonido(if tren then "silbato" else "alarma", 1.4, 1.2)
	local g = Fx.partida
	task.spawn(function()
		for i = 1, 6 do
			franja.Transparency = if i % 2 == 0 then 0.6 else 0.88
			task.wait(0.22)
		end
		franja:Destroy()
		if not self.viva or g ~= Fx.partida or self.ganando then
			return
		end
		local m, c, alto
		if tren then
			m, c, alto = Fx.malla("trenJuguete", CFrame.new(desde), 1.15, { CastShadow = true }), Kit.centro("trenJuguete", 1.15), 0
			Kit.emisor(m, { tex = "humo", color = C(245, 245, 255), tam = { 1.5, 4 }, transp = { 0.3, 1 }, vida = 0.8, vel = 7, abre = 30, rate = 14, dir = Enum.NormalId.Top })
		else
			alto = 5.5
			m = Fx.pieza({ Shape = Enum.PartType.Ball, Size = V(11, 11, 11), CFrame = CFrame.new(desde), Color = C(255, 92, 110), CastShadow = true })
			for i = 0, 1 do
				local b = Kit.malla("anillo", m.CFrame * CFrame.Angles(0, 0, i * math.pi / 2), 1.24, { Color = C(255, 246, 230), Parent = m })
				b:SetAttribute("rel", i)
			end
		end
		local t0, golpeo = os.clock(), false
		local v = 62
		while self.viva and g == Fx.partida do
			local d = (os.clock() - t0) * v
			if d > 244 then
				break
			end
			local p = desde + dir * d + V(0, alto, 0)
			if tren then
				m.CFrame = CFrame.lookAt(p, p + dir) * CFrame.new(0, math.abs(math.sin(d * 0.4)) * 0.4, 0) * c
			else
				m.CFrame = CFrame.lookAt(p, p + dir) * CFrame.Angles(-d / 5.5, 0, 0)
				for _, b in m:GetChildren() do
					if b:IsA("BasePart") then
						b.CFrame = m.CFrame * CFrame.Angles(0, 0, b:GetAttribute("rel") * math.pi / 2)
					end
				end
			end
			self:tocar(p - V(0, alto, 0), 5.4)
			local q = Fx.raiz()
			if q and not golpeo and ((q.Position - p) * V(1, 0, 1)).Magnitude < 7.5 and math.abs(q.Position.Y - p.Y) < 9 then
				golpeo = true
				Cine.sacudir(0.6)
				Fx.empujar(44, p - dir * 3, 0.8)
			end
			task.wait()
		end
		Kit.rafaga(m.Position, { tex = "humo", n = 10, tam = { 3, 7 }, transp = { 0.2, 1 }, vida = 0.7, vel = 10, abre = 180 })
		m:Destroy()
	end)
end

function D:empezar()
	Aguante.empezar(self)
	self.anima = game:GetService("RunService").Heartbeat:Connect(function()
		self:animar()
		self.trofeo.CFrame = CFrame.new(O + V(0, 2.4, 0)) * CFrame.Angles(0, os.clock() * 0.6, 0) * Kit.centro("trofeo", 0.72)
	end)
	self.ctx.zona("El Cuarto de los Juguetes")
end
function D:caer()
	Fx.sonido("caida", 1.5)
	if self.renacer then
		self.renacer = false
		Fx.sonido("fuego", 2)
	end
	self.ctx.aviso("¡Cuidado con el borde de la mesa!")
	self:colocar()
end

function D:mover(ev: any)
	if self.ganando then
		return
	end
	self.moviendo = true
	local lista = {}
	local sube = ev.a == "subir" or ev.a == "final"
	local cuantas = if ev.a == "final" or ev.a == "inicio" then self.TOTAL else ev.n
	if sube then
		for i = 1, self.TOTAL do
			if self.fichas[i].e ~= 1 and #lista < cuantas then
				table.insert(lista, i)
			end
		end
	else
		for i = self.TOTAL, 1, -1 do
			if self.fichas[i].e == 1 and #lista < cuantas then
				table.insert(lista, i)
			end
		end
	end
	self.ctx.cambio(if ev.a == "inicio" then "¡TODAS AL SUELO!" elseif ev.a == "final" then "¡TODAS EN PIE!" else (if sube then "+" else "−") .. #lista .. (if #lista == 1 then " ficha" else " fichas"), sube)
	if #lista == 0 then
		return
	end
	local dura = math.clamp(#lista * 0.035, 0.5, 3.4)
	task.spawn(function()
		local t0, hechas = os.clock(), 0
		while self.viva and hechas < #lista do
			local toca = math.min(#lista, math.ceil((os.clock() - t0) / dura * #lista))
			for k = hechas + 1, toca do
				if sube then
					self:poner(lista[k], k % 2 == 0)
				else
					self:tumbar(lista[k], -1, true)
				end
			end
			hechas = math.max(hechas, toca)
			task.wait()
		end
	end)
	local fin = self.fichas[lista[#lista]].cf
	self:volar(ev, (fin * CFrame.new(0, 3.6, if sube then -7 else 7)).Position, sube, math.max(dura + 0.15, if ev.s == "dragon" then 2.4 else 1.2), if sube then 24 else 15)
	self.moviendo = false
	self:puntos(self.paso)
end

-- Lo que otros mapas resuelven solos, aquí además tira fichas.
function D:accion(ev: any): boolean
	if ev.a == "temblor" then
		self.temblor = os.clock() + ev.n
	elseif ev.a == "empujon" then
		local r = Fx.raiz()
		if r then
			self:tocar(r.Position - V(0, 3, 0), 9)
		end
	elseif ev.a == "ventisca" then
		self.temblor = os.clock() + ev.n * 0.5
	end
	return Aguante.accion(self, ev)
end

function D:ganar()
	if self.ganando then
		return
	end
	self.ganando = true
	self.victorias += 1
	-- La gran cadena: cae la espiral entera hasta el trofeo.
	self:tumbar(1, 1)
	Fx.confeti(O + V(0, 12, 0), 80)
	Cine.encuadre(6, function()
		return O
	end, 60, 95)
	task.spawn(function()
		local g = Fx.partida
		local limite = os.clock() + 60
		while self.viva and g == Fx.partida and self.fichas[self.TOTAL].e ~= 2 and os.clock() < limite do
			-- Se acelera: varias por fotograma hacia el final.
			for i = 1, self.TOTAL do
				if self.fichas[i].e == 1 then
					for k = 0, 1 do
						if self.fichas[i + k] then
							self:tumbar(i + k, 1)
						end
					end
					break
				end
			end
			task.wait(0.03)
		end
		if not self.viva or g ~= Fx.partida then
			return
		end
		Fx.fuegos(12)
		Fx.confeti(O + V(0, 10, 0), 120)
		self.ctx.victoria(self.victorias, self.META)
		task.wait(7)
		if self.viva and g == Fx.partida then
			for _, x in self.fichas do
				x.e = 0
				x.m.Parent = nil
				x.marca.Color = x.apagado
			end
			table.clear(self.cae)
			self.ganando = false
			self:puntos(0)
			self:colocar()
		end
	end)
end

function D:cerrar()
	Fx.alTocar = nil
	if self.anima then
		self.anima:Disconnect()
	end
	for _, x in self.fichas do
		x.m:Destroy()
	end
	Aguante.cerrar(self)
end

return D
