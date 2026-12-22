--!nonstrict
-- Cliente: plaza, cuenta atrás de los portales, eventos de los espectadores y mapa activo.
local Players = game:GetService("Players")
local ReplicatedStorage = game:GetService("ReplicatedStorage")
local RunService = game:GetService("RunService")
local Workspace = game:GetService("Workspace")

local LT = ReplicatedStorage:WaitForChild("LiveTok")
local red = ReplicatedStorage:WaitForChild("Red")
local function mod(n: string): any
	return require(LT:WaitForChild(n))
end
local Calidad = mod("Calidad")
local Acciones, Efectos, Fx, Interfaz, Juegos, Kit = mod("Acciones"), mod("Efectos"), mod("Fx"), mod("Interfaz"), mod("Juegos"), mod("Kit")
local Desastres, Poderes, Cine = mod("Desastres"), mod("Poderes"), mod("Cine")
-- Para añadir un juego: su módulo aquí, sus datos en Juegos.luau y su arena en Plaza.server.luau.
local MAPAS = { torre = mod("Torre"), rey = mod("Rey"), isla = mod("Isla"), autopista = mod("Autopista"), rieles = mod("Rieles"), cielo = mod("Cielo"), parkour = mod("Parkour"), bola = mod("Bola"), domino = mod("Domino") }

local yo = Players.LocalPlayer
local mapa, conectado, escudos, ocupado = nil, false, 0, false
local ui

Calidad.iniciar()
-- Hay un solo jugador por servidor: la lista de jugadores solo estorba.
task.spawn(pcall, function()
	game:GetService("StarterGui"):SetCoreGuiEnabled(Enum.CoreGuiType.PlayerList, false)
end)
yo.CameraMaxZoomDistance = 40

-- ───────── Plaza
local plaza = Workspace:WaitForChild("Plaza")
local girar, fuegos, tornado, corona, logo = {}, {}, nil, nil, nil
task.spawn(function()
	task.wait(1) -- que termine de llegar del servidor
	for _, o in plaza:WaitForChild("Adornos"):GetChildren() do
		Calidad.adorno(o, o:GetAttribute("nivel") or 1)
	end
end)
for _, o in plaza:GetDescendants() do
	if o.Name == "Vortice" then
		for _, im in o:GetDescendants() do
			if im:IsA("ImageLabel") then
				table.insert(girar, { im, o:GetAttribute("giro") })
			end
		end
	elseif o:GetAttribute("fuego") then
		local e = Kit.emisor(o, { tex = "llama", tam = { 1.8, 0.3 }, vida = { 0.3, 0.6 }, vel = { 3, 6 }, abre = 10, rate = 14, luz = 0.8, rot = 0 })
		table.insert(fuegos, e)
	end
end
corona, logo, tornado = plaza:FindFirstChild("Corona"), plaza:FindFirstChild("Logo"), plaza:FindFirstChild("Tornado")
local c0, l0 = corona and corona.CFrame, logo and logo.CFrame
local aros = {}
if tornado then
	for _, a in tornado:GetChildren() do
		aros[a] = a.CFrame
	end
end
Calidad.alCambiar(function()
	for _, e in plaza:GetDescendants() do
		if e:IsA("ParticleEmitter") then
			e.Rate = (e:GetAttribute("rate") or 0) * Calidad.particulas
		end
	end
end)
RunService.RenderStepped:Connect(function()
	if not plaza.Parent then
		return
	end
	local t = os.clock()
	for _, g in girar do
		g[1].Rotation = t * g[2] % 360
	end
	if corona then
		corona.CFrame = c0 * CFrame.new(0, math.sin(t * 1.3) * 1.5, 0) * CFrame.Angles(0, t * 0.7, 0)
	end
	if logo then
		logo.CFrame = l0 * CFrame.new(0, math.sin(t * 1.6) * 0.8, 0) * CFrame.Angles(0, t * 0.9, 0)
	end
	for a, cf in aros do
		local k = tonumber(a.Name)
		a.CFrame = cf * CFrame.new(math.sin(t * 3 + k * 0.6) * k * 0.22, 0, math.cos(t * 2.6 + k * 0.6) * k * 0.22) * CFrame.Angles(math.sin(t * 5 + k) * 0.14, t * 9, 0)
	end
end)

local function alInicio()
	local r = Fx.raiz()
	if r then
		r.Anchored = false
		r.CFrame = CFrame.new(math.random(-4, 4), 12, 62)
		r.AssemblyLinearVelocity = Vector3.zero
	end
end

-- ───────── Entrar y salir
local function salir()
	if ocupado or not mapa then
		return
	end
	ocupado = true
	ui.cortina(true)
	red:FireServer("salir")
	conectado, escudos = false, 0
	local m = mapa
	mapa = nil
	Poderes.limpiar()
	Efectos.limpiar()
	Fx.limpiar()
	m:cerrar()
	plaza.Parent = Workspace
	Fx.cielo(Color3.fromRGB(199, 219, 255), 14, 1.2)
	ui.mapa(nil)
	alInicio()
	task.wait(0.5)
	ui.cortina(false)
	ocupado = false
end

ui = Interfaz.nueva({
	conectar = function(c: string)
		if mapa then
			red:FireServer("codigo", { codigo = c, juego = mapa.nombre })
		end
	end,
	lobby = salir,
})

local propio
local function entrar(id: string)
	if mapa or ocupado or not MAPAS[id] then
		return
	end
	ocupado = true
	local r = Fx.raiz()
	if r then
		r.Anchored = true
	end
	Fx.sonido("portal")
	ui.cuenta(nil)
	ui.cortina(true, id)
	ui.mapa(id)
	local t0 = os.clock()
	local ok, m = pcall(MAPAS[id].nuevo, {
		progreso = ui.progreso, aviso = ui.aviso, victoria = ui.victoria, zona = ui.zona, cambio = ui.cambio, estado = ui.estado, final = ui.final,
		propio = function(ev)
			propio(ev)
		end,
	})
	if not ok then
		warn("[LiveTok] no se pudo abrir " .. id .. ": " .. tostring(m))
		ui.mapa(nil)
		alInicio()
		ui.cortina(false)
		ocupado = false
		return
	end
	mapa = m
	plaza.Parent = nil
	r = Fx.raiz()
	if r then
		r.Anchored = false
	end
	m:empezar()
	-- La cortina se ve al menos un momento, para que se lea la pista.
	task.wait(math.max(0.3, 1.8 - (os.clock() - t0)))
	ui.cortina(false)
	ocupado = false
	red:FireServer("mapa", id)
end

-- ───────── Eventos
local function hacer(d: any)
	if d.a == "escudo" then
		escudos = math.min(20, escudos + d.n)
		Fx.sonido("escudo")
		return
	elseif d.a == "dragon" then
		Poderes.faja(d)
		mapa:accion({ a = "subir", n = d.n, s = "dragon", by = d.by })
		return
	end
	if not (mapa:accion(d) or Desastres.accion(d, mapa) or Poderes.accion(d, mapa)) then
		Efectos.accion(d)
	end
end
-- Eventos que lanza el propio mapa (desastres automáticos): no salen en la lista de espectadores.
propio = function(ev: any)
	if mapa and not ocupado then
		hacer(ev)
	end
end

red.OnClientEvent:Connect(function(tipo: string, d: any)
	if tipo == "conexion" then
		conectado = d.estado == "conectado" or d.estado == "reintentando"
		if mapa then
			ui.conexion(d)
		end
	elseif tipo == "pedir" then
		-- No había código guardado para este juego.
		if mapa and not conectado then
			ui.pedirCodigo()
		end
	elseif tipo == "evento" then
		local info = Acciones.lista[d.a]
		if not info or not mapa then
			return
		end
		local unidad = Juegos[mapa.nombre].unidad
		if info.mala and escudos > 0 then
			escudos -= 1
			Fx.sonido("escudo")
			local r = Fx.raiz()
			if r then
				Fx.plano("aro", CFrame.new(r.Position) * CFrame.Angles(math.pi / 2, 0, 0), 6, 16, Color3.fromRGB(80, 220, 255), 0.4)
			end
			ui.evento(info.icono, d.by, "", true, true)
			return
		end
		Fx.sonido(if info.mala then "malo" else "evento")
		ui.evento(info.icono, d.by, Acciones.texto(d, unidad), info.mala == true, false)
		hacer(d)
	end
end)

-- Burbuja del escudo
local burbuja = Instance.new("Part")
burbuja.Shape = Enum.PartType.Ball
burbuja.Size = Vector3.new(9, 9, 9)
burbuja.Material = Enum.Material.ForceField
burbuja.Color = Color3.fromRGB(34, 211, 238)
burbuja.Anchored = true
burbuja.CanCollide, burbuja.CanTouch, burbuja.CanQuery, burbuja.CastShadow = false, false, false, false
burbuja.Transparency = 1
burbuja.Parent = Workspace

-- ───────── Portales: 5 segundos parado cerca y entras
local ESPERA = 5
local cerca, desde = nil, 0
RunService.Heartbeat:Connect(function()
	local r = Fx.raiz()
	burbuja.Transparency = if escudos > 0 and r then 0 else 1
	if r and escudos > 0 then
		burbuja.CFrame = r.CFrame
	end
	if mapa or ocupado or not r then
		return
	end
	local toca = nil
	local portales = plaza:FindFirstChild("Portales")
	if portales then
		for _, p in portales:GetChildren() do
			local d = r.Position - p.Position
			if (d * Vector3.new(1, 0, 1)).Magnitude < 11 and math.abs(d.Y) < 9 then
				toca = p.Name
				break
			end
		end
	end
	if toca ~= cerca then
		cerca, desde = toca, os.clock()
		if not toca then
			ui.cuenta(nil)
		end
	end
	if cerca then
		local falta = ESPERA - (os.clock() - desde)
		if falta <= 0 then
			local id = cerca
			cerca = nil
			task.spawn(entrar, id)
		else
			ui.cuenta(falta, cerca)
		end
	end
	-- Si se cae al mar en la plaza, vuelve al inicio.
	if r.Position.Y < -3 then
		alInicio()
	end
end)

-- Si el personaje muere, sigue en el mapa desde su punto de control.
yo.CharacterAdded:Connect(function(c)
	c:WaitForChild("HumanoidRootPart")
	c:WaitForChild("Humanoid")
	task.wait(0.3)
	if mapa then
		mapa:reaparece()
	end
end)

task.spawn(function()
	while true do
		task.wait(0.25)
		local l = {}
		for k, s in Efectos.activos() do
			l[k] = Acciones.lista[k].icono .. " " .. s .. " s"
		end
		if escudos > 0 then
			l.escudo = "🛡 ×" .. escudos
		end
		if mapa and mapa.renacer then
			l.fenix = "🦅 ×1"
		end
		ui.activos(l)
	end
end)
task.spawn(function()
	while true do
		red:FireServer("estado", { mapa = if mapa then mapa.nombre else "plaza", paso = if mapa then math.floor(mapa.paso) else 0, total = if mapa then mapa.TOTAL else 0 })
		task.wait(3)
	end
end)
local _ = Cine

-- Solo en Studio: para las pruebas automáticas.
if RunService:IsStudio() then
	_G.LiveTok = { entrar = entrar, salir = salir, mapa = function() return mapa end, evento = function(d) hacer(d) end, ui = ui }
	local b = Instance.new("BindableEvent")
	b.Name = "Prueba"
	b.Parent = ReplicatedStorage
	b.Event:Connect(function(que, dato)
		if que == "entrar" then
			entrar(dato)
		elseif que == "salir" then
			salir()
		elseif que == "calidad" then
			Calidad.poner(dato)
		elseif mapa then
			local ev = Acciones.validar(dato)
			if ev then
				ui.evento(Acciones.lista[ev.a].icono, ev.by, Acciones.texto(ev, Juegos[mapa.nombre].unidad), Acciones.lista[ev.a].mala == true, false)
				hacer(ev)
			end
		end
	end)
end
