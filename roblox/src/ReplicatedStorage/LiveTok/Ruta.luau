--!nonstrict
-- Base de los juegos de «llegar a la meta»: Autopista, Rieles, Carrera al Cielo, Parkour y Bola.
-- Cada juego define: nombre, TOTAL, CONTROL (cada cuánto hay punto de control), UNI (letra de la unidad), META (texto),
-- ZONAS { hasta, nombre, cielo, hora, bruma, aire }, lugar(p) → suelo del recorrido en el paso p, construir() y, si quiere, tic(dt, r, h).
local RunService = game:GetService("RunService")
local Workspace = game:GetService("Workspace")

local Fx = require(script.Parent:WaitForChild("Fx"))
local Kit = require(script.Parent:WaitForChild("Kit"))
local Calidad = require(script.Parent:WaitForChild("Calidad"))
local Meta = require(script.Parent:WaitForChild("Meta"))
local Efectos = require(script.Parent:WaitForChild("Efectos"))
local Cine = require(script.Parent:WaitForChild("Cine"))
local V, C = Vector3.new, Color3.fromRGB

local Ruta = {
	SEC = 10, -- pasos por sección
	ATRAS = 3, -- secciones visibles hacia atrás
	VER = { 6, 9, 14 }, -- secciones visibles hacia delante según la calidad
	CAIDA = 26, -- cuánto hay que caer para volver al control
	ANCHO = 40, -- distancia máxima al recorrido para contar
	RMETA = 18, -- radio de la meta
	VEL = 16,
	VENTANA = 9,
	ALTO = 3.4, -- altura del centro del personaje sobre el suelo
	NAC = 0, -- desvío lateral al reaparecer
}
Ruta.__index = Ruta

function Ruta.heredar(): any
	local c = setmetatable({}, { __index = Ruta })
	c.__index = c
	return c
end

function Ruta.crear(clase: any, ctx: any)
	local self = setmetatable({}, clase)
	self.ctx = ctx
	self.carpeta = Instance.new("Folder")
	self.carpeta.Name = clase.nombre
	self.secciones, self.moviles = {}, {}
	self.paso, self.control, self.zonaN = 0, 0, 0
	self.victorias, self.puesto, self.golpeado = 0, 0, 0
	self.moviendo, self.ganando, self.renacer = false, false, false
	self.viva = true
	self.cola = {}
	self:construir()
	self:mostrar()
	self.carpeta.Parent = Workspace
	return self
end

-- ───────── Colocar cosas en el recorrido
-- CFrame sobre el suelo en el paso p, mirando hacia la meta. x = lado, y = altura.
function Ruta:en(p: number, x: number?, y: number?): CFrame
	local a, b = self.lugar(p), self.lugar(p + 0.5)
	local d = (b - a) * V(1, 0, 1)
	return CFrame.lookAt(a, a + d) * CFrame.new(x or 0, y or 0, 0)
end
-- Tramo recto entre dos pasos (con su pendiente), centrado. Devuelve también el largo.
function Ruta:tramo(p0: number, p1: number): (CFrame, number)
	local a, b = self.lugar(p0), self.lugar(p1)
	return CFrame.lookAt((a + b) / 2, b), (b - a).Magnitude
end
function Ruta:sec(p: number): Folder
	local k = math.floor(math.clamp(p, 0, self.TOTAL) / self.SEC)
	local f = self.secciones[k]
	if not f then
		f = Instance.new("Folder")
		f.Name = "S" .. k
		self.secciones[k] = f
	end
	return f
end
-- Modelo a un lado del recorrido. nivel: calidad mínima para verlo.
function Ruta:pon(nombre: string, p: number, x: number, y: number, giro: number, esc: any, props: any?, nivel: number?): MeshPart
	props = props or {}
	props.Parent = self:sec(p)
	if props.CastShadow == nil then
		props.CastShadow = true
	end
	local m = Kit.malla(nombre, self:en(p, x, y) * CFrame.Angles(0, giro, 0), esc, props)
	if nivel and nivel > 1 then
		Calidad.adorno(m, nivel)
	end
	return m
end
-- Caja invisible que choca.
function Ruta:solido(p: number, cf: CFrame, tam: Vector3): Part
	return Kit.pieza({ Name = "Solido", Size = tam, CFrame = cf, Transparency = 1, CastShadow = false, Parent = self:sec(p) })
end

-- ───────── Cosas que se mueven
-- f(t, dt, r) se llama solo si el jugador está cerca del paso p.
function Ruta:movil(p: number, f: (number, number, BasePart?) -> ()): any
	local m = { p = p, f = f }
	table.insert(self.moviles, m)
	return m
end
-- Plataforma móvil: lleva encima al jugador. cf(t) da su posición.
function Ruta:plataforma(p: number, pieza: BasePart, cf: (number) -> CFrame)
	self:movil(p, function(t, _, r)
		local antes, ahora = pieza.CFrame, cf(t)
		pieza.CFrame = ahora
		if r and self.piso == pieza and not r.Anchored then
			local rel = antes:ToObjectSpace(r.CFrame)
			local nuevo = ahora * rel
			local _, giro = nuevo:ToOrientation()
			r.CFrame = CFrame.new(nuevo.Position) * CFrame.Angles(0, giro, 0)
		end
	end)
end

-- ───────── Golpes
function Ruta:protegido(): boolean
	return self.moviendo or self.ganando or os.clock() - self.puesto < 2.2
end
-- Empujón con un respiro entre golpes. Devuelve true si golpeó.
function Ruta:golpe(desde: Vector3, fuerza: number, arriba: number?): boolean
	local r = Fx.raiz()
	if not r or r.Anchored or self:protegido() or os.clock() - self.golpeado < 0.9 then
		return false
	end
	self.golpeado = os.clock()
	Cine.sacudir(0.5)
	Fx.empujar(fuerza, desde, arriba)
	return true
end
-- Choque fuerte: vuelas y vuelves al último punto de control.
function Ruta:arrollar(desde: Vector3, dir: Vector3, vel: number, texto: string)
	local r, h = Fx.raiz()
	if not r or not h or r.Anchored or self:protegido() or self.arrollado then
		return
	end
	self.arrollado = true
	Fx.sonido("golpazo")
	Cine.sacudir(1.2)
	Cine.destello(C(255, 240, 230), 0.2)
	Fx.empujar(20, desde, 0.5)
	r.AssemblyLinearVelocity = dir * math.min(110, vel) + V(0, 62, 0)
	Fx.plano("onda", CFrame.new(r.Position), 3, 20, Color3.new(1, 1, 1), 0.35)
	local g = Fx.partida
	task.delay(1.15, function()
		self.arrollado = false
		if self.viva and g == Fx.partida and not self.moviendo and not self.ganando then
			self:caer(texto)
		end
	end)
end

-- ───────── Partida
function Ruta:mostrar()
	local k = math.floor(self.paso / self.SEC)
	local hasta = k + self.VER[Calidad.nivel]
	if self.vk == k and self.vh == hasta then
		return
	end
	self.vk, self.vh = k, hasta
	for i, f in self.secciones do
		local debe = i >= k - self.ATRAS and i <= hasta
		local esta = f.Parent ~= nil
		if debe ~= esta then
			f.Parent = if debe then self.carpeta else nil
		end
	end
end

function Ruta:poner(p: number)
	local r = Fx.raiz()
	self.paso = p
	self.puesto = os.clock()
	self.control = math.min(p - p % self.CONTROL, self.TOTAL - self.CONTROL)
	self:mostrar()
	if r then
		r.Anchored = false
		-- Encima de lo que haya (un vagón, una losa), nunca dentro.
		local cf = self:en(p, self.NAC, 0)
		local y = 0
		if self.rayo then
			local toca = Workspace:Raycast(cf.Position + V(0, 24, 0), V(0, -34, 0), self.rayo)
			if toca and toca.Instance ~= self.ayuda then
				y = toca.Position.Y - cf.Position.Y
			else
				self:apoyo(cf)
			end
		end
		r.CFrame = cf * CFrame.new(0, y + self.ALTO + 0.6, 0)
		r.AssemblyLinearVelocity = Vector3.zero
		r.AssemblyAngularVelocity = Vector3.zero
		-- Si la cámara quedó mirando hacia atrás, vuelve a mirar el camino.
		local cam = Workspace.CurrentCamera
		local frente = self:en(p).LookVector
		if cam and (p == 0 or (cam.CFrame.LookVector * V(1, 0, 1)).Unit:Dot(frente) < 0.35) then
			cam.CFrame = CFrame.lookAt(r.Position - frente * 13 + V(0, 6, 0), r.Position + frente * 6)
		end
	end
	self:avisar()
end

-- Losa de luz que recibe al jugador si el regalo lo deja sobre el vacío. Dura unos segundos.
function Ruta:apoyo(cf: CFrame)
	if self.ayuda then
		self.ayuda:Destroy()
	end
	local a = Kit.pieza({ Name = "Ayuda", Shape = Enum.PartType.Cylinder, Size = V(1, 13, 13), CFrame = cf * CFrame.new(0, -0.5, 0) * CFrame.Angles(0, 0, math.rad(90)), Color = C(150, 235, 255), Material = Enum.Material.Neon, Transparency = 0.25, Parent = self.carpeta })
	self.ayuda = a
	task.delay(3.2, function()
		for i = 1, 12 do
			if not a.Parent then
				return
			end
			a.Transparency = if i % 2 == 0 then 0.25 else 0.75
			task.wait(0.13)
		end
		a:Destroy()
	end)
end

function Ruta:avisar()
	local z = 1
	for i, d in self.ZONAS do
		if self.paso < d.hasta then
			z = i
			break
		end
		z = i
	end
	if z ~= self.zonaN then
		self.zonaN = z
		local d = self.ZONAS[z]
		Fx.cielo(d.cielo, d.hora, d.bruma)
		self.ctx.zona(d.nombre)
		if self.aire then
			self.aire:ClearAllChildren()
			if d.aire then
				Kit.emisor(self.aire, d.aire)
			end
		end
	end
	self.ctx.progreso(self.paso, self.TOTAL)
end

function Ruta:empezar()
	self.aire = Kit.humo({ Name = "Aire", Size = V(80, 46, 80), Transparency = 1, Parent = self.carpeta })
	Efectos.vel = self.VEL
	local rayo = RaycastParams.new()
	rayo.FilterType = Enum.RaycastFilterType.Include
	rayo.FilterDescendantsInstances = { self.carpeta }
	rayo.RespectCanCollide = true
	self.rayo = rayo
	self:poner(0)
	self.conexion = RunService.Heartbeat:Connect(function(dt)
		dt = math.min(dt, 0.1)
		local t = os.clock()
		local r, h = Fx.raiz()
		local toca = r and Workspace:Raycast(r.Position, V(0, -5.5, 0), rayo)
		self.piso = toca and toca.Instance
		local lejos = (self.VER[Calidad.nivel] + 1) * self.SEC
		for _, m in self.moviles do
			if m.p > self.paso - 40 and m.p < self.paso + lejos then
				m.f(t, dt, r)
			end
		end
		if r and h then
			self:vigilar(r)
			if self.tic then
				self:tic(dt, r, h)
			end
		end
		local cam = Workspace.CurrentCamera
		if cam then
			self.aire.CFrame = CFrame.new(cam.CFrame.Position + cam.CFrame.LookVector * 26)
		end
	end)
	task.spawn(function()
		while self.viva do
			local ev = table.remove(self.cola, 1)
			if ev then
				local ok, e = pcall(self.mover, self, ev)
				if not ok then
					warn("[LiveTok] " .. tostring(e))
					local r = Fx.raiz()
					if r then
						r.Anchored = false
					end
				end
				self.moviendo = #self.cola > 0
			else
				task.wait(0.05)
			end
		end
	end)
end

function Ruta:vigilar(r: BasePart)
	if self.moviendo or self.ganando or self.arrollado then
		return
	end
	if r.Position.Y < self.lugar(self.paso).Y - self.CAIDA then
		self:caer()
		return
	end
	local mejor, d2 = nil, self.ANCHO * self.ANCHO
	local q = r.Position - V(0, self.ALTO, 0)
	for p = math.max(0, self.paso - self.VENTANA), math.min(self.TOTAL, self.paso + self.VENTANA) do
		local d = q - self.lugar(p)
		local m = d.X * d.X + d.Z * d.Z + d.Y * d.Y * 0.6
		if m < d2 then
			mejor, d2 = p, m
		end
	end
	if mejor and mejor ~= self.paso then
		self.paso = mejor
		self:mostrar()
		local c = mejor - mejor % self.CONTROL
		if c > self.control and mejor < self.TOTAL then
			self.control = c
			self:celebrarControl(r, c)
		end
		self:avisar()
	end
	if self.paso >= self.TOTAL - 1 and (q - self.lugar(self.TOTAL)).Magnitude < self.RMETA then
		self.paso = self.TOTAL
		self:avisar()
		self:meta()
	end
end

function Ruta:celebrarControl(r: BasePart, c: number)
	Fx.sonido("control")
	Fx.plano("aro", CFrame.new(r.Position - V(0, self.ALTO - 0.4, 0)), 4, 28, C(255, 220, 90), 0.7)
	Kit.rafaga(r.Position, { tex = "destello", n = 26, color = { Color3.new(1, 1, 1), C(255, 214, 80) }, tam = { 1.6, 0 }, vida = { 0.6, 1.1 }, vel = { 12, 26 }, abre = 70, acel = V(0, -24, 0), luz = 1 })
	self.ctx.aviso("Punto de control: " .. c .. " " .. self.UNI)
end

function Ruta:caer(texto: string?)
	if self.renacer then
		self.renacer = false
		Fx.sonido("fuego", 2)
		self.ctx.aviso("¡El fénix te salva! Sigues donde estabas")
		self:poner(math.min(self.paso, self.TOTAL - 1))
		Fx.plano("aro", self:en(self.paso, 0, 1), 3, 24, C(255, 170, 60), 0.6)
		return
	end
	Fx.sonido("caida", 1.5)
	local c = math.min(self.control, self.TOTAL - self.CONTROL)
	self.ctx.aviso(texto or (if c > 0 then "Vuelves al punto " .. c else "Vuelves a la salida"))
	self:poner(c)
end

function Ruta:meta()
	Meta.contar(self, function()
		local r = Fx.raiz()
		local d = r and r.Position - self.lugar(self.TOTAL)
		return d ~= nil and not self.moviendo and self.paso >= self.TOTAL - 4 and (d * V(1, 0, 1)).Magnitude < self.RMETA + 3 and d.Y > -5
	end, function()
		self:ganar()
	end)
end
function Ruta:ganar()
	if self.ganando then
		return
	end
	self.ganando = true
	self.victorias += 1
	local r = Fx.raiz()
	if r then
		Fx.confeti(r.Position, 120)
		Fx.fuegos(12)
	end
	self.ctx.victoria(self.victorias, self.META)
	task.delay(7, function()
		if self.viva then
			self.ganando = false
			self:poner(0)
		end
	end)
end

-- Viaje por el recorrido con la animación del estilo.
function Ruta:mover(ev: any)
	self.moviendo = true
	local r = Fx.raiz()
	if not r or self.ganando then
		return
	end
	local desde = self.paso
	local hasta = if ev.a == "inicio" then 0 elseif ev.a == "final" then self.TOTAL elseif ev.a == "subir" then desde + ev.n else desde - ev.n
	hasta = math.clamp(hasta, 0, self.TOTAL)
	self.ctx.cambio(if ev.a == "inicio" then "AL INICIO" elseif ev.a == "final" then "¡META!" else (if ev.a == "subir" then "+" else "−") .. ev.n .. " " .. self.UNI, hasta > desde or ev.a == "final")
	if hasta == desde then
		return
	end
	local dif = math.abs(hasta - desde)
	local dura = math.clamp(0.6 + dif * 0.03, 0.7, 4) * (if ev.s == "dragon" then 1.5 else 1)
	local quitar = Fx.viaje(r, ev.s, hasta > desde)
	r.Anchored = true
	local t0, ultimo = os.clock(), desde
	local alto = math.min(16, 5 + dif * 0.5)
	while self.viva and r.Parent do
		local k = math.min(1, (os.clock() - t0) / dura)
		local e = if k < 0.5 then 2 * k * k else 1 - (-2 * k + 2) ^ 2 / 2
		local p = desde + (hasta - desde) * e
		r.CFrame = self:en(p, 0, self.ALTO + 0.6 + math.sin(k * math.pi) * alto)
		local entero = math.floor(p + 0.5)
		if entero ~= ultimo then
			ultimo = entero
			self.paso = entero
			self:mostrar()
			self:avisar()
		end
		if k >= 1 then
			break
		end
		RunService.RenderStepped:Wait()
	end
	quitar()
	if not self.viva then
		return
	end
	self:poner(hasta)
	Fx.plano("onda", self:en(hasta, 0, 0.5), 3, 18, Color3.new(1, 1, 1), 0.4)
	task.wait(0.12)
end

function Ruta:accion(ev: any): boolean
	if ev.a == "subir" or ev.a == "bajar" or ev.a == "inicio" or ev.a == "final" then
		-- Movimientos seguidos en la misma dirección se juntan para no hacer cola eterna.
		local u = self.cola[#self.cola]
		if u and u.a == ev.a and (ev.a == "subir" or ev.a == "bajar") then
			u.n = math.min(self.TOTAL, u.n + ev.n)
		elseif #self.cola < 40 then
			table.insert(self.cola, table.clone(ev))
		end
		return true
	end
	return if self.propia then self:propia(ev) else false
end

function Ruta:reaparece()
	self.cola = {}
	self.moviendo, self.arrollado = false, false
	self:poner(self.control)
end

function Ruta:cerrar()
	self.viva = false
	if self.conexion then
		self.conexion:Disconnect()
	end
	if self.alCerrar then
		self:alCerrar()
	end
	local r = Fx.raiz()
	if r then
		r.Anchored = false
	end
	for _, f in self.secciones do
		Calidad.olvidar(f)
		f:Destroy()
	end
	Calidad.olvidar(self.carpeta)
	self.carpeta:Destroy()
end

-- ───────── Piezas comunes
-- Meta: arco con corona, banderas y suelo a cuadros.
function Ruta:arcoMeta(ancho: number)
	local p = self.TOTAL
	local f = self:sec(p)
	local cf = self:en(p)
	for i = -4, 3 do
		for k = 0, 1 do
			Kit.humo({ Size = V(ancho / 8, 0.12, 4), CFrame = cf * CFrame.new((i + 0.5) * ancho / 8, 0.12, 8 + k * 4), Color = if (i + k) % 2 == 0 then C(250, 250, 255) else C(36, 30, 56), Parent = f })
		end
	end
	for _, s in { -1, 1 } do
		Kit.malla("torreon", cf * CFrame.new(s * (ancho / 2 + 3), -0.4, 10), 0.95, { CastShadow = true, Parent = f })
		Kit.malla("techo", cf * CFrame.new(s * (ancho / 2 + 3), 16.6, 10), 0.92, { Color = C(255, 196, 60), CastShadow = true, Parent = f })
		Kit.malla("bandera", cf * CFrame.new(s * (ancho / 2 - 2), 0, -8), 1.1, { Color = C(255, 90, 140), CastShadow = true, Parent = f })
	end
	local cinta = Kit.pieza({ Size = V(ancho + 2, 6, 1), CFrame = cf * CFrame.new(0, 19, 10), Color = C(60, 36, 110), CanCollide = false, Parent = f })
	Kit.rotulo(cinta, "META", C(255, 226, 92), Enum.NormalId.Back)
	Kit.rotulo(cinta, "META", C(255, 226, 92))
	Kit.pieza({ Size = V(ancho + 3, 7, 0.7), CFrame = cf * CFrame.new(0, 19, 10), Color = C(255, 214, 90), CanCollide = false, Parent = f })
	-- Tope detrás de la meta para no pasarse corriendo.
	self:solido(p, cf * CFrame.new(0, 18, -21), V(ancho + 8, 40, 2))
	local n = math.floor(ancho / 7.4)
	for i = 1, n do
		Kit.malla("valla", cf * CFrame.new((i - (n + 1) / 2) * ancho / n, 0, -20), V(ancho / n / 7.4, 1, 1), { CastShadow = true, Parent = f })
	end
	local corona = Kit.malla("corona", cf * CFrame.new(0, 26, 10), 1.8, { Parent = f })
	local c0 = corona.CFrame
	self:movil(p, function(t)
		corona.CFrame = c0 * CFrame.new(0, math.sin(t * 1.6), 0) * CFrame.Angles(0, t, 0)
	end)
end

-- Terreno a lo largo del recorrido: bloques de 256 centrados. altura/material reciben coordenadas respecto a ORIGEN.
function Ruta:terreno(z0: number, z1: number, y0: number, y1: number, altura: any, material: any)
	local O = self.ORIGEN
	self.altura = altura
	local z = z0
	while z > z1 do
		local cx = math.floor(((self.lugar(math.clamp(-(z - 128) / self.LARGO, 0, self.TOTAL)) - O).X) / 4 + 0.5) * 4
		local cz = z - 128
		Kit.terreno({
			centro = V(O.X + cx, 0, O.Z + cz), radio = 128, y0 = y0, y1 = y1, agua = self.AGUA, pausa = true,
			altura = function(x, zz)
				return altura(x + cx, zz + cz)
			end,
			material = function(x, zz, h, y)
				return material(x + cx, zz + cz, h, y)
			end,
		})
		z -= 256
	end
end

-- Altura del terreno en un punto del mundo.
function Ruta:suelo(pos: Vector3): number
	return self.altura(pos.X - self.ORIGEN.X, pos.Z - self.ORIGEN.Z)
end

return Ruta
