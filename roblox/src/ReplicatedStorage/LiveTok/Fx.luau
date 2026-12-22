--!nonstrict
-- Efectos visuales y de sonido compartidos por todos los mapas.
local Workspace = game:GetService("Workspace")
local TweenService = game:GetService("TweenService")
local RunService = game:GetService("RunService")
local Lighting = game:GetService("Lighting")
local Debris = game:GetService("Debris")
local SoundService = game:GetService("SoundService")
local Players = game:GetService("Players")

local Kit = require(script.Parent:WaitForChild("Kit"))
local Calidad = require(script.Parent:WaitForChild("Calidad"))
local Cine = require(script.Parent:WaitForChild("Cine"))

local V, C, M = Vector3.new, Color3.fromRGB, Enum.Material
-- alTocar(pos, radio): lo define el mapa que quiera enterarse de cada golpe en el suelo.
local Fx = { sonidoActivo = true, partida = 0, alTocar = nil }
local COLORES = { C(168, 85, 247), C(236, 72, 153), C(34, 211, 238), C(250, 204, 21), C(74, 222, 128) }
Fx.COLORES = COLORES

-- Todo lo que crean los eventos vive aquí, para poder borrarlo de golpe al salir del mapa.
Fx.carpeta = Instance.new("Folder")
Fx.carpeta.Name = "Efectos"
Fx.carpeta.Parent = Workspace
function Fx.limpiar()
	Fx.partida += 1
	Fx.carpeta:ClearAllChildren()
	for _, s in SoundService:GetChildren() do
		if s:IsA("Sound") then
			s:Destroy()
		end
	end
end

-- Sonido por nombre. dura: corte en segundos (con desvanecido).
function Fx.sonido(nombre: string, dura: number?, tono: number?): Sound?
	local s = Kit.sonidos[nombre]
	if not s or not Fx.sonidoActivo then
		return nil
	end
	local o = Instance.new("Sound")
	o.SoundId, o.Volume, o.PlaybackSpeed = s[1], s[2], s[3] * (tono or 1)
	o.Parent = SoundService
	o:Play()
	local fin = dura or s[4]
	task.delay(fin, function()
		if o.Parent then
			TweenService:Create(o, TweenInfo.new(0.5), { Volume = 0 }):Play()
			Debris:AddItem(o, 0.6)
		end
	end)
	return o
end

function Fx.raiz(): (BasePart?, Humanoid?)
	local c = Players.LocalPlayer.Character
	if not c then
		return nil, nil
	end
	local h = c:FindFirstChildOfClass("Humanoid")
	return c:FindFirstChild("HumanoidRootPart"), if h and h.Health > 0 then h else nil
end

local rayo = RaycastParams.new()
rayo.FilterType = Enum.RaycastFilterType.Exclude
-- Suelo debajo de un punto. Si no hay, devuelve el punto un poco más abajo y false.
function Fx.suelo(p: Vector3, alto: number?, fondo: number?): (Vector3, boolean)
	rayo.FilterDescendantsInstances = { Players.LocalPlayer.Character, Fx.carpeta }
	local t = Workspace:Raycast(p + V(0, alto or 6, 0), V(0, -(fondo or 60), 0), rayo)
	return if t then t.Position else p - V(0, 3, 0), t ~= nil
end

function Fx.tween(o: Instance, t: number, props: any, estilo: any?, dir: any?): Tween
	local w = TweenService:Create(o, TweenInfo.new(t, estilo or Enum.EasingStyle.Quad, dir or Enum.EasingDirection.Out), props)
	w:Play()
	return w
end
function Fx.malla(nombre: string, cf: CFrame, esc: any, props: any?): MeshPart
	props = props or {}
	props.Parent = Fx.carpeta
	return Kit.malla(nombre, cf, esc, props)
end
function Fx.pieza(props: any): Part
	props.Parent = props.Parent or Fx.carpeta
	return Kit.humo(props)
end

-- Textura plana en el suelo (o con la orientación de `cf`) que crece y se desvanece.
function Fx.plano(tex: string, cf: CFrame, d0: number, d1: number, color: Color3, dura: number, transp: number?): Part
	local p = Fx.pieza({ Size = V(d0, 0.05, d0), CFrame = cf, Transparency = 1 })
	for _, cara in { Enum.NormalId.Top, Enum.NormalId.Bottom } do
		local d = Instance.new("Decal")
		d.Texture, d.Face, d.Color3, d.Transparency = Kit.tex[tex], cara, color, transp or 0
		d.Parent = p
		Fx.tween(d, dura, { Transparency = 1 }, Enum.EasingStyle.Quad, Enum.EasingDirection.In)
	end
	Fx.tween(p, dura, { Size = V(d1, 0.05, d1) })
	Debris:AddItem(p, dura + 0.05)
	return p
end
function Fx.luz(pos: Vector3, color: Color3, alcance: number, dura: number)
	if Calidad.nivel == 1 then
		return
	end
	local p = Fx.pieza({ Size = V(1, 1, 1), Position = pos, Transparency = 1 })
	local l = Instance.new("PointLight")
	l.Color, l.Range, l.Brightness = color, math.min(60, alcance), 6
	l.Parent = p
	Fx.tween(l, dura, { Brightness = 0 })
	Debris:AddItem(p, dura)
end

-- Marca roja que avisa dónde va a caer algo.
function Fx.diana(pos: Vector3, radio: number, dura: number, color: Color3?)
	local c = color or C(255, 60, 60)
	local p = Fx.pieza({ Size = V(radio * 2, 0.05, radio * 2), Position = pos + V(0, 0.25, 0), Transparency = 1 })
	local d = Instance.new("Decal")
	d.Texture, d.Face, d.Color3 = Kit.tex.aro, Enum.NormalId.Top, c
	d.Parent = p
	local q = Fx.pieza({ Size = V(0.5, 0.05, 0.5), Position = pos + V(0, 0.3, 0), Transparency = 1 })
	local e = d:Clone()
	e.Texture = Kit.tex.brillo
	e.Parent = q
	Fx.tween(q, dura, { Size = V(radio * 2.2, 0.05, radio * 2.2) }, Enum.EasingStyle.Linear)
	Debris:AddItem(p, dura)
	Debris:AddItem(q, dura)
end

-- Golpe contra el suelo: onda, polvo, chispas, grieta, luz, temblor y empujón si estás cerca.
function Fx.impacto(pos: Vector3, radio: number, color: Color3, fuerza: number?, sonido: string?)
	if Fx.alTocar then
		Fx.alTocar(pos, radio * 1.6)
	end
	Fx.sonido(sonido or "explosion")
	Fx.plano("onda", CFrame.new(pos + V(0, 0.4, 0)), radio * 0.5, radio * 3.4, Color3.new(1, 1, 1):Lerp(color, 0.35), 0.55)
	Fx.plano("aro", CFrame.new(pos + V(0, 0.8, 0)), radio * 0.3, radio * 4.6, color, 0.75, 0.2)
	Fx.plano("grieta", CFrame.new(pos + V(0, 0.15, 0)) * CFrame.Angles(0, math.random() * 6, 0), radio * 1.6, radio * 2, C(40, 26, 36), 2.6)
	local bola = Fx.pieza({ Shape = Enum.PartType.Ball, Size = Vector3.one * radio * 0.6, Position = pos, Color = Color3.new(1, 1, 1):Lerp(color, 0.25), Material = M.Neon })
	Fx.tween(bola, 0.35, { Size = Vector3.one * radio * 2, Transparency = 1 })
	Debris:AddItem(bola, 0.4)
	Kit.rafaga(pos, { tex = "humo", n = 16, color = { color:Lerp(Color3.new(1, 1, 1), 0.3), C(120, 110, 130) }, tam = { radio * 0.25, radio * 0.75, radio * 0.9 }, transp = { 0.1, 0.35, 1 }, vida = { 0.7, 1.4 }, vel = { radio * 1.2, radio * 3 }, abre = 180, arrastre = 4, giro = 60 })
	Kit.rafaga(pos, { tex = "destello", n = 26, color = { Color3.new(1, 1, 1), color }, tam = { radio * 0.22, 0 }, vida = { 0.4, 0.9 }, vel = { radio * 3, radio * 7 }, abre = 180, acel = V(0, -40, 0), luz = 1, brillo = 2 })
	Fx.luz(pos + V(0, 3, 0), color, radio * 4, 0.6)
	local r = Fx.raiz()
	if r then
		local d = (r.Position - pos).Magnitude
		Cine.sacudir(math.clamp(1.5 - d / (radio * 9), 0, 1.4))
		if fuerza and d < radio * 1.5 then
			Fx.empujar(fuerza, pos)
		end
	end
end

-- Se guarda aparte porque la niebla la quita un momento.
Fx.atmosfera = Lighting:WaitForChild("Atmosfera", 10)
local base = { color = C(199, 219, 255), hora = 14, bruma = 1.2 }
local encima = 0
local DIA = { fuera = Lighting.OutdoorAmbient, dentro = Lighting.Ambient }
local function pintar(color: Color3, hora: number, bruma: number, dura: number)
	-- De noche sube la luz ambiental para que siempre se vea por dónde pisas.
	local noche = hora < 6 or hora > 18
	local luz = color:Lerp(C(150, 140, 200), 0.4)
	Fx.tween(Lighting, dura, { ClockTime = hora, OutdoorAmbient = if noche then luz else DIA.fuera, Ambient = if noche then luz else DIA.dentro })
	if Fx.atmosfera then
		Fx.tween(Fx.atmosfera, dura, { Color = color, Decay = color:Lerp(C(150, 180, 240), 0.35), Haze = bruma })
	end
end
function Fx.cielo(color: Color3, hora: number?, bruma: number?)
	base = { color = color, hora = hora or 14, bruma = bruma or 1.2 }
	if encima == 0 then
		pintar(base.color, base.hora, base.bruma, 2)
	end
end
-- Cielo momentáneo de un desastre; al terminar vuelve el de la zona.
function Fx.cieloMomento(color: Color3, hora: number, bruma: number, dura: number)
	encima += 1
	pintar(color, hora, bruma, 1)
	task.delay(dura, function()
		encima -= 1
		if encima == 0 then
			pintar(base.color, base.hora, base.bruma, 1.5)
		end
	end)
end

-- Empuja al personaje. Con `desde` sale despedido en dirección contraria a ese punto.
function Fx.empujar(fuerza: number, desde: Vector3?, arriba: number?)
	local r, h = Fx.raiz()
	if not r or not h or r.Anchored then
		return
	end
	local dir
	if desde then
		local d = (r.Position - desde) * V(1, 0, 1)
		dir = if d.Magnitude > 0.5 then d.Unit else V(math.random() - 0.5, 0, math.random() - 0.5).Unit
	else
		local a = math.random() * math.pi * 2
		dir = V(math.cos(a), 0, math.sin(a))
	end
	h.PlatformStand = true
	r.AssemblyLinearVelocity = dir * fuerza + V(0, fuerza * (arriba or 0.9), 0)
	r.AssemblyAngularVelocity = V(math.random(-8, 8), math.random(-8, 8), math.random(-8, 8))
	Fx.sonido("golpe", 0.8)
	Kit.rafaga(r.Position, { tex = "destello", n = 8, color = C(255, 240, 150), tam = { 2.2, 0 }, vida = { 0.2, 0.4 }, vel = { 12, 26 }, abre = 180, luz = 1 })
	task.delay(0.7, function()
		if h.Parent then
			h.PlatformStand = false
			h:ChangeState(Enum.HumanoidStateType.GettingUp)
		end
	end)
end

function Fx.confeti(pos: Vector3, cuantos: number)
	for i, c in COLORES do
		Kit.rafaga(pos + V(0, 3, 0), { tex = if i % 2 == 0 then "petalo" else "rbxasset://textures/particles/SquareParticle.png", n = cuantos / 5, color = c, tam = { 0.8, 0.8, 0.5 }, transp = { 0, 0, 0, 1 }, vida = { 2, 3.4 }, vel = { 24, 48 }, abre = 75, acel = V(0, -26, 0), arrastre = 1.2, giro = 260 })
	end
	Fx.sonido("globo")
end
function Fx.fuegos(n: number)
	local g = Fx.partida
	task.spawn(function()
		for i = 1, n do
			local r = Fx.raiz()
			if not r or g ~= Fx.partida then
				return
			end
			local a = math.random() * math.pi * 2
			local p = r.Position + V(math.cos(a) * math.random(18, 40), -4, math.sin(a) * math.random(18, 40))
			local c = COLORES[1 + i % #COLORES]
			local q = Fx.malla("cohete", CFrame.new(p), 0.35)
			local e = Kit.emisor(q, { tex = "brillo", color = C(255, 210, 110), tam = { 0.8, 0 }, vida = 0.5, rate = 50, luz = 1 })
			local f = p + V(math.random(-6, 6), math.random(34, 52), math.random(-6, 6))
			Fx.tween(q, 0.8, { Position = f }, Enum.EasingStyle.Quad, Enum.EasingDirection.In)
			task.delay(0.8, function()
				if q.Parent then
					e.Enabled = false
					q:Destroy()
					Fx.sonido("fuegos", 1.6, 0.9 + math.random() * 0.4)
					Kit.rafaga(f, { tex = "destello", n = 60, color = { Color3.new(1, 1, 1), c, c }, tam = { 2.6, 1.4, 0 }, transp = { 0, 0, 1 }, vida = { 0.9, 1.5 }, vel = { 26, 32 }, abre = 180, arrastre = 2.2, acel = V(0, -9, 0), luz = 1, brillo = 2 })
					Fx.luz(f, c, 60, 0.7)
				end
			end)
			task.wait(0.32)
		end
	end)
end

function Fx.tnt(alExplotar: (Vector3) -> ())
	local g = Fx.partida
	local r0 = Fx.raiz()
	if not r0 then
		return
	end
	local p = Fx.malla("dinamita", CFrame.new(r0.Position + V(0, 12, 0)), 0.9)
	local chispa = Instance.new("Attachment")
	chispa.Position = V(1, 3.2, 0)
	chispa.Parent = p
	Kit.emisor(chispa, { tex = "destello", color = { C(255, 240, 150), C(255, 110, 40) }, tam = { 1.4, 0 }, vida = { 0.2, 0.4 }, vel = { 5, 10 }, abre = 80, rate = 50, luz = 1 })
	local t = Kit.cartel(p, "3", { ancho = 5, alto = 3.4, y = 5.5, color = C(255, 226, 92), encima = true })
	task.spawn(function()
		local t0, ultimo = os.clock(), 0
		while os.clock() - t0 < 1.8 and g == Fx.partida do
			local k = (os.clock() - t0) / 1.8
			local r = Fx.raiz()
			if r then
				p.CFrame = CFrame.new(r.Position + V(0, 13 - 7.5 * k * k, 0)) * CFrame.Angles(math.sin(k * 20) * 0.12, k * 6, 0)
			end
			local n = 3 - math.floor(k * 3)
			if n ~= ultimo then
				ultimo = n
				t.Text = tostring(n)
				Fx.sonido("cuenta", 0.3, 1.2)
			end
			p.Color = if math.floor(k * k * 26) % 2 == 0 then Color3.new(1, 1, 1) else C(255, 130, 120)
			RunService.RenderStepped:Wait()
		end
		local donde = p.Position
		p:Destroy()
		if g == Fx.partida then
			Cine.destello(C(255, 240, 200), 0.25)
			Fx.impacto(donde, 9, C(255, 140, 50))
			alExplotar(donde)
		end
	end)
end

local ARRIBA = { "cohete", "globo", "resorte", "cometa", "dragon", "fenix" }
local ABAJO = { "guante", "ola", "rayo", "ovni", "puno" }

-- Decora un viaje del jugador. Devuelve la función que lo limpia.
function Fx.viaje(r: BasePart, estilo: string, sube: boolean): () -> ()
	local lista = if sube then ARRIBA else ABAJO
	if not table.find(lista, estilo) then
		estilo = lista[math.random(if sube then 4 else 4)]
	end
	local piezas = {}
	local t0 = os.clock()
	-- mueve(t) devuelve el desfase respecto al jugador; sin ella queda fijo.
	local function pon(nombre: string, cf: CFrame, esc: any, props: any?, mueve: any?): MeshPart
		local p = Fx.malla(nombre, r.CFrame * cf, esc, props)
		table.insert(piezas, { p = p, c = cf * Kit.centro(nombre, if type(esc) == "number" then esc else 1), m = mueve })
		return p
	end
	local color = if sube then COLORES[3] else C(255, 80, 70)
	Fx.sonido(if sube then "viaje" else "golpazo")

	if estilo == "cohete" then
		for _, x in { -1.9, 1.9 } do
			local p = pon("cohete", CFrame.new(x, -3, 1.3), 0.62)
			local a = Instance.new("Attachment")
			a.Position = V(0, -2.8, 0)
			a.Parent = p
			Kit.emisor(a, { tex = "llama", color = Color3.new(1, 1, 1), tam = { 1.6, 0.3 }, vida = { 0.2, 0.35 }, vel = { 12, 18 }, abre = 8, rate = 40, luz = 0.8, dir = Enum.NormalId.Bottom })
			Kit.emisor(a, { tex = "humo", color = C(235, 235, 245), tam = { 1, 3.4 }, transp = { 0.3, 1 }, vida = { 0.7, 1.1 }, vel = 5, abre = 20, rate = 18, dir = Enum.NormalId.Bottom })
		end
		color = C(255, 170, 60)
	elseif estilo == "globo" then
		for i = 1, 6 do
			local a = i / 6 * math.pi * 2
			pon("globo", CFrame.new(math.cos(a) * 1.7, 6 + (i % 2) * 1.4, math.sin(a) * 1.7), 0.8, { Color = COLORES[1 + i % 5] }, function(t)
				return CFrame.Angles(math.sin(t * 2 + i) * 0.12, 0, math.cos(t * 2.3 + i) * 0.12)
			end)
		end
	elseif estilo == "resorte" then
		pon("espiral", CFrame.new(0, -8.6, 0), 1.05)
		color = COLORES[2]
	elseif estilo == "cometa" then
		pon("cristales", CFrame.new(0, -4, 0) * CFrame.Angles(math.pi, 0, 0), 1, { Color = COLORES[4], Material = M.Neon })
		Kit.emisor(piezas[1].p, { tex = "destello", color = { Color3.new(1, 1, 1), COLORES[4] }, tam = { 2.4, 0 }, vida = { 0.5, 1 }, vel = 6, abre = 180, rate = 45, luz = 1 })
		color = COLORES[4]
	elseif estilo == "dragon" then
		-- Dragón original: serpentea en espiral y lleva al jugador sobre la cabeza.
		Fx.sonido("rugido", 3)
		color = C(60, 230, 170)
		local n = if Calidad.nivel == 1 then 9 else 15
		for i = 0, n do
			local nombre = if i == 0 then "dragonCabeza" else "dragonCuerpo"
			local e = if i == 0 then 1.05 else 1.1 - i / n * 0.62
			pon(nombre, CFrame.new(), e, nil, function(t)
				local u = t * 5 - i * 0.42
				local function q(w: number, j: number): Vector3
					local ancho = math.min(6.5, j * 1.6)
					return V(math.cos(w) * ancho, -4.4 - j * 1.5, math.sin(w) * ancho)
				end
				local a, b = q(u, i), q(u - 0.42, i + 1)
				return if i == 0 then CFrame.new(0, -4.6, -1) * CFrame.Angles(0.25, math.sin(t * 3) * 0.2, 0) else CFrame.lookAt(a, a * 2 - b)
			end)
		end
	elseif estilo == "fenix" then
		color = C(255, 150, 50)
		local p = pon("fenix", CFrame.new(0, 3.4, 2), 0.95, nil, function(t)
			return CFrame.Angles(0.35 + math.sin(t * 9) * 0.12, 0, 0)
		end)
		Kit.emisor(p, { tex = "llama", tam = { 2.4, 0.4 }, vida = { 0.4, 0.8 }, vel = { 2, 6 }, abre = 60, rate = 45, luz = 0.9 })
	elseif estilo == "guante" then
		pon("guante", CFrame.new(0, 0, -6) * CFrame.Angles(0, math.pi, 0), 1.15, nil, function(t)
			return CFrame.new(0, 0, -math.max(0, 1 - t * 6) * 12)
		end)
		Cine.destello(Color3.new(1, 1, 1), 0.12)
		Cine.sacudir(0.8)
	elseif estilo == "ola" then
		color = C(50, 150, 240)
		local p = pon("ola", CFrame.new(0, -5, 5), 0.85)
		Kit.emisor(p, { tex = "gota", color = C(225, 246, 255), tam = { 1.4, 0.4 }, vida = { 0.4, 0.8 }, vel = { 10, 24 }, abre = 70, acel = V(0, -40, 0), rate = 70, luz = 0.3 })
		Fx.sonido("agua", 2.5)
	elseif estilo == "rayo" then
		color = C(255, 235, 90)
		pon("rayo", CFrame.new(0, 7, 0), 1.2, { Material = M.Neon })
		Cine.destello(C(255, 250, 210), 0.2)
		Fx.sonido("trueno", 2.5)
	elseif estilo == "puno" then
		color = C(255, 160, 80)
		pon("puno", CFrame.new(0, 7, 0) * CFrame.Angles(-math.pi / 2, 0, 0), 1.3)
		Cine.sacudir(1)
	else -- ovni
		color = C(120, 255, 170)
		pon("ovni", CFrame.new(0, 11, 0), 1.1, nil, function(t)
			return CFrame.Angles(math.sin(t * 3) * 0.12, t * 5, 0)
		end)
		local haz = Fx.pieza({ Shape = Enum.PartType.Cylinder, Size = V(14, 7, 7), Color = color, Material = M.Neon, Transparency = 0.7 })
		table.insert(piezas, { p = haz, c = CFrame.new(0, 4, 0) * CFrame.Angles(0, 0, math.pi / 2) })
	end

	-- Estela
	local a0, a1 = Instance.new("Attachment"), Instance.new("Attachment")
	a0.Position, a1.Position = V(0, 1.8, 0), V(0, -1.8, 0)
	a0.Parent, a1.Parent = r, r
	local tr = Instance.new("Trail")
	tr.Attachment0, tr.Attachment1 = a0, a1
	tr.Color, tr.Transparency = ColorSequence.new(color, Color3.new(1, 1, 1)), NumberSequence.new(0.15, 1)
	tr.Lifetime, tr.LightEmission, tr.FaceCamera = 0.8, 0.7, true
	tr.Parent = r
	Cine.lineas(0.5)
	local sigue = RunService.RenderStepped:Connect(function()
		local t = os.clock() - t0
		for _, x in piezas do
			x.p.CFrame = r.CFrame * (if x.m then x.m(t) * x.c else x.c)
		end
	end)
	return function()
		sigue:Disconnect()
		tr.Enabled = false
		Debris:AddItem(tr, 1)
		Debris:AddItem(a0, 1)
		Debris:AddItem(a1, 1)
		for _, x in piezas do
			for _, e in x.p:GetDescendants() do
				if e:IsA("ParticleEmitter") then
					e.Enabled = false
				end
			end
			Fx.tween(x.p, 0.3, { Transparency = 1 })
			Debris:AddItem(x.p, 0.8)
		end
	end
end

-- Objetos sueltos que caen y empujan. `que`: lista de modelos.
local COSAS = { { "barril", 0.9 }, { "calavera", 0.6 }, { "hongo", 0.5 }, { "roca", 0.55 }, { "slime", 0.6 }, { "gema", 0.9 }, { "globo", 0.7 }, { "corazon", 0.8 } }
function Fx.lluvia(cuantos: number)
	local g = Fx.partida
	task.spawn(function()
		local ultimo = 0
		for i = 1, cuantos do
			local r = Fx.raiz()
			if g ~= Fx.partida then
				return
			end
			if r and #Fx.carpeta:GetChildren() < Calidad.sueltos * 3 then
				local d = COSAS[math.random(#COSAS)]
				local p = Fx.malla(d[1], CFrame.new(r.Position + V(math.random(-13, 13), math.random(38, 55), math.random(-13, 13))) * CFrame.Angles(math.random() * 6, math.random() * 6, 0), d[2], if d[1] == "slime" or d[1] == "gema" or d[1] == "globo" then { Color = COLORES[math.random(5)] } else nil)
				p.CanCollide, p.CanTouch, p.Anchored = true, true, false
				p.AssemblyLinearVelocity = V(0, -40, 0)
				p.AssemblyAngularVelocity = V(math.random(-9, 9), math.random(-9, 9), math.random(-9, 9))
				p.Touched:Connect(function(o)
					local yo = Players.LocalPlayer.Character
					if yo and o:IsDescendantOf(yo) and os.clock() - ultimo > 0.8 and p.AssemblyLinearVelocity.Magnitude > 18 then
						ultimo = os.clock()
						Fx.empujar(20, p.Position)
					end
				end)
				Debris:AddItem(p, 4.5)
			end
			task.wait(0.09)
		end
	end)
end

return Fx
