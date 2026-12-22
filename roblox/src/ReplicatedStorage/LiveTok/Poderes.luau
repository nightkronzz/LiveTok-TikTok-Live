--!nonstrict
-- Poderes estilo anime. Nombres, dibujos y técnicas propios: no se usa nada de ninguna serie.
-- El «guerrero sombra» que ataca es una silueta del propio avatar del jugador.
local RunService = game:GetService("RunService")
local Debris = game:GetService("Debris")
local Players = game:GetService("Players")

local Kit = require(script.Parent:WaitForChild("Kit"))
local Fx = require(script.Parent:WaitForChild("Fx"))
local Cine = require(script.Parent:WaitForChild("Cine"))
local Efectos = require(script.Parent:WaitForChild("Efectos"))
local Calidad = require(script.Parent:WaitForChild("Calidad"))
local V, C, M = Vector3.new, Color3.fromRGB, Enum.Material
local BLANCO = Color3.new(1, 1, 1)

local P = {}
local POSE = { apunta = "rbxassetid://507770453", alza = "rbxassetid://507770677", tajo = "rbxassetid://522635514", estoque = "rbxassetid://522638767", cae = "rbxassetid://507767968" }

local function lado(d: number): Vector3
	local a = math.random() * math.pi * 2
	return V(math.cos(a) * d, 0, math.sin(a) * d)
end
-- Espera con salida: false si el jugador dejó el mapa.
local function espera(t: number, g: number, f: ((number) -> ())?): boolean
	local t0 = os.clock()
	while os.clock() - t0 < t do
		RunService.RenderStepped:Wait()
		if g ~= Fx.partida then
			return false
		end
		if f then
			f(math.min(1, (os.clock() - t0) / t))
		end
	end
	return true
end

-- Copia del avatar en silueta. solo = false: con sus colores (clones).
local function guerrero(cf: CFrame, color: Color3, pose: string?, solo: boolean?): Model?
	local yo = Players.LocalPlayer.Character
	if not yo then
		return nil
	end
	local antes = yo.Archivable
	yo.Archivable = true
	local c = yo:Clone()
	yo.Archivable = antes
	if not c then
		return nil
	end
	c.Name = "Guerrero"
	for _, o in c:GetDescendants() do
		if o:IsA("LuaSourceContainer") or o:IsA("Trail") or o:IsA("ParticleEmitter") or o:IsA("Sound") then
			o:Destroy()
		elseif o:IsA("BasePart") then
			o.CanCollide, o.CanTouch, o.CanQuery, o.Massless = false, false, false, true
		end
	end
	local h = c:FindFirstChildOfClass("Humanoid")
	local r = c:FindFirstChild("HumanoidRootPart")
	if not h or not r then
		c:Destroy()
		return nil
	end
	h.DisplayDistanceType = Enum.HumanoidDisplayDistanceType.None
	h.HealthDisplayType = Enum.HumanoidHealthDisplayType.AlwaysOff
	h.PlatformStand = true
	r.Anchored = true
	c:PivotTo(cf)
	if solo ~= false then
		local l = Instance.new("Highlight")
		l.FillColor, l.OutlineColor, l.FillTransparency = C(12, 8, 24), color, 0.05
		l.Parent = c
		Kit.emisor(r, { tex = "llama", color = { BLANCO, color }, tam = { 3.6, 0.6 }, transp = { 0.3, 1 }, vida = { 0.4, 0.8 }, vel = { 8, 15 }, abre = 16, rate = 40, luz = 1, rot = 0 })
	end
	c.Parent = Fx.carpeta
	local an = h:FindFirstChildOfClass("Animator")
	if pose and an then
		pcall(function()
			local a = Instance.new("Animation")
			a.AnimationId = POSE[pose]
			local t = an:LoadAnimation(a)
			t.Priority = Enum.AnimationPriority.Action4
			t.Looped = pose ~= "apunta"
			t:Play(0.1)
		end)
	end
	return c
end
local function esfumar(c: Model?)
	if c and c.Parent then
		Kit.rafaga(c:GetPivot().Position, { tex = "humo", n = 12, tam = { 2, 5 }, transp = { 0.1, 1 }, vida = { 0.5, 0.9 }, vel = { 6, 14 }, abre = 180, arrastre = 3 })
		c:Destroy()
	end
end
-- Bola de energía de tres capas. Devuelve la función que la coloca (posición, diámetro).
local function bola(color: Color3): ({ Part }, (Vector3, number) -> ())
	local a = Fx.pieza({ Shape = Enum.PartType.Ball, Material = M.Neon, Color = BLANCO, Size = Vector3.one })
	local b = Fx.pieza({ Shape = Enum.PartType.Ball, Material = M.Neon, Color = color, Transparency = 0.55, Size = Vector3.one })
	local c = Fx.pieza({ Shape = Enum.PartType.Ball, Material = M.ForceField, Color = color, Size = Vector3.one })
	Kit.emisor(a, { tex = "electrico", color = { BLANCO, color }, tam = { 4, 6 }, vida = { 0.1, 0.22 }, rate = 22, luz = 1, brillo = 2 })
	return { a, b, c }, function(p: Vector3, d: number)
		local k = 1 + math.sin(os.clock() * 40) * 0.05
		a.Size, b.Size, c.Size = Vector3.one * d * 0.72, Vector3.one * d * k, Vector3.one * d * 1.35 * k
		a.Position, b.Position, c.Position = p, p, p
	end
end
-- Partículas que se juntan hacia un punto (carga).
local function absorbe(p: Vector3, color: Color3, dura: number, radio: number)
	local q = Fx.pieza({ Shape = Enum.PartType.Ball, Size = Vector3.one * radio * 2, Position = p, Transparency = 1 })
	local e = Kit.emisor(q, { tex = "brillo", color = { color, BLANCO }, tam = { 1.6, 0.2 }, transp = { 1, 0, 0 }, vida = 0.5, vel = radio * 2, rate = 70, luz = 1, forma = Enum.ParticleEmitterShape.Sphere })
	e.ShapeInOut = Enum.ParticleEmitterShapeInOut.Inward
	e.ShapeStyle = Enum.ParticleEmitterShapeStyle.Surface
	task.delay(dura, function()
		e.Enabled = false
	end)
	Debris:AddItem(q, dura + 0.8)
end
local function frente(r: BasePart, d: number, alto: number): Vector3
	local cam = workspace.CurrentCamera.CFrame.LookVector * V(1, 0, 1)
	return r.Position + (if cam.Magnitude > 0.1 then cam.Unit else V(0, 0, -1)) * d + V(0, alto, 0)
end

function P.esfera(ev: any, g: number)
	local r = Fx.raiz()
	if not r then
		return
	end
	local color = C(70, 170, 255)
	local de = frente(r, 46, 16)
	local w = guerrero(CFrame.lookAt(de, r.Position), color, "alza")
	local partes, pon = bola(color)
	Fx.sonido("carga", 1.6)
	absorbe(de + V(0, 9, 0), color, 1.2, 16)
	Cine.encuadre(2.5, function()
		return partes[1].Position
	end, 20, 6, 0.3)
	pon(de + V(0, 5, 0), 1)
	Cine.oscurecer(C(0, 10, 40), 0.75, 2)
	if not espera(1.25, g, function(k)
		pon(de + V(0, 5 + k * 6, 0), 1 + k * 13)
		Cine.sacudir(0.25 + k * 0.4)
	end) then
		return
	end
	Fx.sonido("sonico", 2)
	Cine.lineas(0.6, C(190, 226, 255))
	local a = de + V(0, 11, 0)
	espera(0.55, g, function(k)
		local q = Fx.raiz()
		pon(a:Lerp(if q then q.Position else r.Position, k * k), 14)
	end)
	for _, p in partes do
		p:Destroy()
	end
	if g ~= Fx.partida then
		return
	end
	local q = Fx.raiz()
	if q then
		Cine.destello(C(200, 230, 255), 0.4)
		Cine.fov(16)
		Fx.impacto(Fx.suelo(q.Position), 14, color, 46)
		Fx.plano("sello", CFrame.new(q.Position), 6, 46, color, 0.9)
	end
	esfumar(w)
end

function P.rayoenergia(ev: any, g: number)
	local r = Fx.raiz()
	if not r then
		return
	end
	local color = C(255, 190, 60)
	local de = frente(r, 52, 5)
	local w = guerrero(CFrame.lookAt(de, r.Position), color, "apunta")
	local partes, pon = bola(color)
	local mano = de + (r.Position - de).Unit * 4 + V(0, 0.8, 0)
	Fx.sonido("carga", 1.2)
	absorbe(mano, color, 0.9, 12)
	Cine.encuadre(2.5, function()
		return mano
	end, 19, 7, 0.42)
	Cine.oscurecer(C(40, 16, 0), 0.75, 2.4)
	if not espera(1, g, function(k)
		pon(mano, 1 + k * 5)
		Cine.sacudir(0.2 + k * 0.4)
	end) then
		return
	end
	Fx.sonido("laser", 2)
	Cine.lineas(1, C(255, 240, 190))
	Cine.destello(C(255, 240, 200), 0.3)
	Cine.fov(14)
	local q0 = Fx.raiz()
	local fin = if q0 then q0.Position else r.Position
	local dir = (fin - mano).Unit
	local capas = {}
	for i, d in { { 1, BLANCO, 0 }, { 1.7, color, 0.45 }, { 2.6, color, 0.75 } } do
		capas[i] = { p = Fx.pieza({ Shape = Enum.PartType.Cylinder, Material = M.Neon, Color = d[2], Transparency = d[3], Size = V(1, 1, 1) }), k = d[1] }
	end
	local aros = {}
	for i = 1, 4 do
		aros[i] = Fx.malla("anillo", CFrame.new(mano), 1, { Material = M.Neon, Color = color, Transparency = 0.2 })
	end
	local golpe = false
	espera(1.1, g, function(k)
		local largo = math.min(1, k * 7) * 170
		local grueso = (if k < 0.8 then 5.4 else 5.4 * (1 - (k - 0.8) * 5)) * (1 + math.sin(os.clock() * 60) * 0.08)
		pon(mano, 6.5 * math.max(0.1, 1 - k * 0.6))
		local cf = CFrame.lookAt(mano, mano + dir) * CFrame.new(0, 0, -largo / 2) * CFrame.Angles(0, math.pi / 2, 0)
		for _, c in capas do
			c.p.Size = V(math.max(0.1, largo), math.max(0.05, grueso * c.k), math.max(0.05, grueso * c.k))
			c.p.CFrame = cf
		end
		for i, a in aros do
			local t = (k * 2 + i / 4) % 1
			a.CFrame = CFrame.lookAt(mano + dir * t * 90, mano + dir * 200) * CFrame.Angles(math.pi / 2, 0, 0)
			a.Size = V(8.6, 0.5, 8.6) * (0.8 + t)
		end
		Cine.sacudir(0.8)
		local q = Fx.raiz()
		if q and k > 0.1 and k < 0.85 then
			local rel = q.Position - mano
			local fuera = (rel - dir * rel:Dot(dir)).Magnitude
			if fuera < 7 and not golpe then
				golpe = true
				Fx.empujar(52, q.Position - dir * 5, 0.6)
				Fx.impacto(q.Position, 7, color, nil, "explosion2")
			end
		end
	end)
	for _, c in capas do
		c.p:Destroy()
	end
	for _, a in aros do
		a:Destroy()
	end
	for _, p in partes do
		p:Destroy()
	end
	esfumar(w)
end

function P.puno(ev: any, g: number)
	local r = Fx.raiz()
	if not r then
		return
	end
	local color = C(255, 140, 60)
	Fx.diana(Fx.suelo(r.Position), 13, 1, color)
	Fx.sonido("rugido", 1.5, 0.7)
	local p = Fx.malla("puno", CFrame.new(r.Position + V(0, 90, 0)), 3.2)
	local e = Kit.emisor(p, { tex = "llama", tam = { 9, 2 }, vida = { 0.3, 0.6 }, vel = 4, abre = 180, rate = 50, luz = 0.8, giro = 40 })
	Cine.oscurecer(C(40, 10, 0), 0.7, 1.6)
	Cine.encuadre(1.7, function()
		local q = Fx.raiz() or r
		return q.Position + V(0, math.min(34, p.Position.Y - q.Position.Y), 0)
	end, 24, 3)
	local cae = CFrame.Angles(-math.pi / 2, 0, 0) * Kit.centro("puno", 3.2)
	if not espera(1, g, function(k)
		local q = Fx.raiz()
		local s = if q then q.Position else r.Position
		p.CFrame = CFrame.new(s + V(0, 80 - k ^ 4 * 72, 0)) * CFrame.Angles(0, k * 2, 0) * cae
	end) then
		return
	end
	local q = Fx.raiz()
	if q then
		Cine.destello(BLANCO, 0.25)
		Cine.fov(18)
		Fx.impacto(Fx.suelo(q.Position), 13, color, 34)
		Efectos.accion({ a = "mini", n = 3 })
	end
	e.Enabled = false
	Fx.tween(p, 0.5, { Transparency = 1 }, Enum.EasingStyle.Quad, Enum.EasingDirection.In)
	Debris:AddItem(p, 0.8)
end

function P.corte(ev: any, g: number)
	local r = Fx.raiz()
	if not r then
		return
	end
	local color = C(190, 120, 255)
	local de = frente(r, 26, 0)
	local w = guerrero(CFrame.lookAt(de, V(r.Position.X, de.Y, r.Position.Z)), color, "estoque")
	Fx.sonido("metal", 1)
	Cine.oscurecer(C(16, 0, 36), 0.85, 1.9)
	Cine.encuadre(2, function()
		return de
	end, 20, 5, 0.9)
	if not espera(0.4, g) then
		return
	end
	-- Cruza al jugador de lado a lado.
	if w then
		local fin = r.Position + (r.Position - de) * V(1, 0, 1)
		w:PivotTo(CFrame.lookAt(V(fin.X, de.Y, fin.Z), V(fin.X, de.Y, fin.Z) + (fin - de) * V(1, 0, 1)))
	end
	Cine.lineas(0.9, C(230, 210, 255))
	for i = 1, 11 do
		local q = Fx.raiz()
		if not q or g ~= Fx.partida then
			return
		end
		local cf = CFrame.new(q.Position + V(math.random(-2, 2), math.random(-1, 2), math.random(-2, 2))) * CFrame.Angles(math.random() * 6, math.random() * 6, math.random() * 6)
		Fx.plano("tajo", cf, 7, 19, if i % 2 == 0 then BLANCO else color, 0.26)
		if i % 2 == 1 then
			Fx.sonido("espada", 0.4, 0.9 + math.random() * 0.5)
		end
		Cine.sacudir(0.45)
		task.wait(0.06)
	end
	-- Silencio… y el golpe llega después.
	if not espera(0.35, g) then
		return
	end
	local q = Fx.raiz()
	if q then
		Cine.destello(C(230, 200, 255), 0.35)
		Cine.fov(14)
		Fx.sonido("gong", 2)
		for i = 0, 3 do
			Fx.plano("tajo", CFrame.new(q.Position) * CFrame.Angles(math.pi / 2, 0, i * math.pi / 2 + 0.6), 10, 44, color, 0.5)
		end
		Fx.impacto(q.Position, 8, color, 40, "sonico")
	end
	esfumar(w)
end

function P.clones(ev: any, g: number)
	local r = Fx.raiz()
	if not r then
		return
	end
	local n = if Calidad.nivel == 1 then math.min(4, ev.n) else ev.n
	local cs = {}
	for i = 1, n do
		local a = i / n * math.pi * 2
		local p = r.Position + V(math.cos(a) * 17, 0, math.sin(a) * 17)
		Kit.rafaga(p, { tex = "humo", n = 10, tam = { 2, 5 }, transp = { 0, 1 }, vida = { 0.5, 1 }, vel = { 5, 12 }, abre = 180, arrastre = 3 })
		cs[i] = guerrero(CFrame.lookAt(p, r.Position), BLANCO, "estoque", false)
		Fx.sonido("puf", 0.6, 0.9 + i * 0.08)
		task.wait(0.07)
	end
	if not espera(0.5, g) then
		return
	end
	for i, c in cs do
		local q = Fx.raiz()
		if not q or not c or g ~= Fx.partida then
			break
		end
		local a = c:GetPivot().Position
		local d = (q.Position - a) * V(1, 0, 1)
		local b = q.Position + (if d.Magnitude > 0.1 then d.Unit else V(1, 0, 0)) * 9
		Fx.sonido("golpazo", 0.4, 1.2)
		local pego = false
		espera(0.22, g, function(k)
			c:PivotTo(CFrame.lookAt(a:Lerp(b, k), b + d))
			if k > 0.5 and not pego then
				pego = true
				Cine.sacudir(0.5)
				Fx.empujar(17, a, 0.7)
			end
		end)
		esfumar(c)
		task.wait(0.05)
	end
end

function P.agujero(ev: any, g: number)
	local r = Fx.raiz()
	if not r then
		return
	end
	local c = frente(r, 24, 10)
	Fx.sonido("vacio", 4)
	Cine.encuadre(1.8, function()
		return c
	end, 18, 6, 0.3)
	Fx.cieloMomento(C(60, 30, 100), 21, 2, ev.n + 1)
	local nucleo = Fx.pieza({ Shape = Enum.PartType.Ball, Size = Vector3.one, Position = c, Color = C(4, 0, 10), Material = M.Neon })
	local borde = Fx.pieza({ Shape = Enum.PartType.Ball, Size = Vector3.one, Position = c, Color = C(170, 90, 255), Material = M.ForceField })
	local discos = {}
	for i, col in { C(190, 110, 255), C(255, 170, 90) } do
		local p = Fx.pieza({ Size = V(1, 0.05, 1), Position = c, Transparency = 1 })
		for _, cara in { Enum.NormalId.Top, Enum.NormalId.Bottom } do
			local d = Instance.new("Decal")
			d.Texture, d.Face, d.Color3 = Kit.tex.vortice, cara, col
			d.Parent = p
		end
		discos[i] = p
	end
	absorbe(c, C(200, 140, 255), ev.n, 26)
	espera(ev.n, g, function(k)
		local e = math.min(1, k * 6) * math.min(1, (1 - k) * 8)
		local d = 9 * e * (1 + math.sin(os.clock() * 14) * 0.04) + 0.1
		nucleo.Size, borde.Size = Vector3.one * d, Vector3.one * d * 1.25
		for i, p in discos do
			p.Size = V(d * (3.6 + i), 0.05, d * (3.6 + i))
			p.CFrame = CFrame.new(c) * CFrame.Angles(0.35 * i, 0, 0.25) * CFrame.Angles(0, -os.clock() * (4 + i), 0)
		end
		local q = Fx.raiz()
		if q and not q.Anchored then
			local x = c - q.Position
			if x.Magnitude < 70 and x.Magnitude > 2 then
				q.AssemblyLinearVelocity += x.Unit * V(1, 0.75, 1) * math.clamp(90 / x.Magnitude, 1, 5)
			end
			Cine.sacudir(math.clamp(12 / x.Magnitude, 0.15, 0.7))
		end
	end)
	for _, p in { nucleo, borde, discos[1], discos[2] } do
		p:Destroy()
	end
	if g == Fx.partida then
		Cine.destello(C(200, 150, 255), 0.35)
		Fx.impacto(c, 12, C(180, 100, 255), 38, "explosion2")
	end
end

function P.ilusion(ev: any)
	Efectos.accion(ev)
	local r = Fx.raiz()
	if r then
		Fx.plano("sello", CFrame.new(Fx.suelo(r.Position) + V(0, 0.3, 0)), 4, 40, C(255, 60, 90), 1.6)
		Kit.rafaga(r.Position + V(0, 4, 0), { tex = "petalo", n = 50, color = { C(255, 90, 120), C(120, 0, 30) }, tam = { 1.2, 0.8 }, transp = { 0, 0, 1 }, vida = { 1.6, 2.8 }, vel = { 10, 24 }, abre = 180, arrastre = 1.4, giro = 220 })
	end
end
function P.aura(ev: any)
	Efectos.accion(ev)
end
function P.fenix(ev: any, g: number, mapa: any)
	local r = Fx.raiz()
	if not r then
		return
	end
	mapa.renacer = true
	Fx.sonido("fuego", 3)
	Cine.destello(C(255, 190, 90), 0.4)
	local p = Fx.malla("fenix", CFrame.new(r.Position), 1.15)
	Kit.emisor(p, { tex = "llama", tam = { 3.4, 0.6 }, vida = { 0.5, 0.9 }, vel = { 2, 7 }, abre = 90, rate = 60, luz = 0.9 })
	espera(1.8, g, function(k)
		local q = Fx.raiz() or r
		local a = k * 9
		local d = 15 * (1 - k * 0.85)
		local pos = q.Position + V(math.cos(a) * d, 2 + k * 9, math.sin(a) * d)
		p.CFrame = CFrame.lookAt(pos, pos + V(-math.sin(a), 0.25, math.cos(a))) * CFrame.Angles(0, 0, math.sin(k * 40) * 0.12 - 0.35)
	end)
	if g == Fx.partida then
		local q = Fx.raiz() or r
		Fx.plano("sello", CFrame.new(Fx.suelo(q.Position) + V(0, 0.3, 0)), 4, 28, C(255, 160, 50), 1.2)
		Kit.rafaga(q.Position, { tex = "llama", n = 40, tam = { 3, 0.5 }, vida = { 0.5, 1 }, vel = { 14, 30 }, abre = 180, luz = 1 })
	end
	p:Destroy()
end

local COLOR = {
	esfera = { C(40, 110, 230), C(130, 220, 255) }, rayoenergia = { C(220, 120, 20), C(255, 232, 120) }, aura = { C(220, 150, 0), C(255, 244, 150) },
	puno = { C(210, 60, 20), C(255, 190, 100) }, corte = { C(90, 30, 190), C(224, 180, 255) }, clones = { C(70, 90, 130), C(230, 240, 255) },
	agujero = { C(60, 10, 120), C(206, 140, 255) }, ilusion = { C(160, 0, 40), C(255, 130, 150) }, fenix = { C(220, 70, 10), C(255, 210, 90) },
	dragon = { C(0, 130, 90), C(150, 255, 200) },
}
local TITULO = { esfera = "¡ESFERA ESTELAR!", rayoenergia = "¡RAYO DESTRUCTOR!", aura = "¡AURA DORADA!", puno = "¡PUÑO COLOSAL!", corte = "¡MIL CORTES!", clones = "¡CLONES DE HUMO!", agujero = "¡AGUJERO NEGRO!", ilusion = "¡ILUSIÓN CARMESÍ!", fenix = "¡VUELO DEL FÉNIX!", dragon = "¡DRAGÓN ESMERALDA!" }

function P.faja(ev: any)
	local c = COLOR[ev.a]
	if c then
		Cine.faja(TITULO[ev.a], ev.by, c[1], c[2])
	end
end

-- De uno en uno para que se luzcan. Si se juntan muchos, se salta la presentación para no quedarse atrás.
local cola, ocupado = {}, false
function P.accion(ev: any, mapa: any): boolean
	if not COLOR[ev.a] or ev.a == "dragon" then
		return false
	end
	if #cola >= 30 then
		return true
	end
	table.insert(cola, { ev, mapa, Fx.partida })
	if ocupado then
		return true
	end
	ocupado = true
	task.spawn(function()
		while #cola > 0 do
			local x = table.remove(cola, 1)
			if x[3] == Fx.partida then
				if #cola < 3 then
					P.faja(x[1])
					if Cine.activo then
						task.wait(0.55)
					end
				end
				local hecho = false
				task.spawn(function()
					local ok, e = pcall(P[x[1].a], x[1], x[3], x[2])
					if not ok then
						warn("[LiveTok] " .. x[1].a .. ": " .. tostring(e))
					end
					hecho = true
				end)
				-- Los largos (agujero) dejan pasar al siguiente a los 3 s.
				local t0 = os.clock()
				while not hecho and os.clock() - t0 < 3 do
					task.wait(0.05)
				end
			end
		end
		ocupado = false
	end)
	return true
end
function P.limpiar()
	table.clear(cola)
end

return P
