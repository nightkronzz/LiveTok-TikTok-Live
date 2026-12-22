--!nonstrict
-- Interfaz: código, ajustes, progreso, cuenta del portal, cortina de carga, avisos y efectos activos.
local Players = game:GetService("Players")
local TweenService = game:GetService("TweenService")
local RunService = game:GetService("RunService")

local Fx = require(script.Parent:WaitForChild("Fx"))
local Kit = require(script.Parent:WaitForChild("Kit"))
local Cine = require(script.Parent:WaitForChild("Cine"))
local Calidad = require(script.Parent:WaitForChild("Calidad"))
local Juegos = require(script.Parent:WaitForChild("Juegos"))

local C = Color3.fromRGB
local MORADO, ROSA, CIAN = C(124, 58, 237), C(236, 72, 153), C(56, 214, 255)
local FONDO, FONDO2, BLANCO, SUAVE = C(22, 15, 42), C(44, 32, 82), Color3.new(1, 1, 1), C(200, 188, 232)
local VERDE, ROJO, AMBAR, GRIS = C(52, 211, 113), C(255, 84, 96), C(255, 200, 60), C(110, 105, 135)
local TITULO, TEXTO, FINO = Font.fromEnum(Enum.Font.LuckiestGuy), Font.fromEnum(Enum.Font.FredokaOne), Font.fromEnum(Enum.Font.BuilderSansBold)
local E = Enum.EasingStyle

local Interfaz = {}

local function n(clase: string, props: any, padre: Instance?): any
	local o = Instance.new(clase)
	for k, v in props do
		o[k] = v
	end
	o.Parent = padre
	return o
end
local function tw(o: Instance, t: number, props: any, estilo: any?, dir: any?)
	local w = TweenService:Create(o, TweenInfo.new(t, estilo or E.Quad, dir or Enum.EasingDirection.Out), props)
	w:Play()
	return w
end
local function redondo(o: Instance, r: number)
	n("UICorner", { CornerRadius = UDim.new(0, r) }, o)
end
local function borde(o: Instance, c: Color3, g: number, texto: boolean?): UIStroke
	return n("UIStroke", { Color = c, Thickness = g, ApplyStrokeMode = if texto then Enum.ApplyStrokeMode.Contextual else Enum.ApplyStrokeMode.Border }, o)
end
local function grad(o: Instance, a: Color3, b: Color3, rot: number?): UIGradient
	return n("UIGradient", { Color = ColorSequence.new(a, b), Rotation = rot or 90 }, o)
end
local function texto(props: any, padre: Instance): TextLabel
	local t = n("TextLabel", { BackgroundTransparency = 1, FontFace = TEXTO, TextColor3 = BLANCO, TextSize = 20, TextWrapped = true }, nil)
	for k, v in props do
		t[k] = v
	end
	t.Parent = padre
	return t
end
-- Botón con muelle: crece al pasar por encima y se hunde al pulsar.
local function vivo(b: GuiButton, alPulsar: () -> ())
	local s = n("UIScale", {}, b)
	b.AutoButtonColor = false
	b.MouseEnter:Connect(function()
		tw(s, 0.15, { Scale = 1.07 }, E.Back)
	end)
	b.MouseLeave:Connect(function()
		tw(s, 0.15, { Scale = 1 })
	end)
	b.MouseButton1Down:Connect(function()
		tw(s, 0.07, { Scale = 0.92 })
	end)
	b.Activated:Connect(function()
		tw(s, 0.3, { Scale = 1 }, E.Elastic)
		Fx.sonido("boton")
		alPulsar()
	end)
end

function Interfaz.nueva(ctx: any): any
	local ui = {}
	local pg = Players.LocalPlayer:WaitForChild("PlayerGui")
	local pantalla = n("ScreenGui", { Name = "LiveTok", ResetOnSpawn = false, IgnoreGuiInset = false, DisplayOrder = 10, ZIndexBehavior = Enum.ZIndexBehavior.Sibling }, pg)
	local tapa = n("ScreenGui", { Name = "Cortina", ResetOnSpawn = false, IgnoreGuiInset = true, DisplayOrder = 20, ZIndexBehavior = Enum.ZIndexBehavior.Sibling }, pg)
	local escalas = { n("UIScale", {}, pantalla), n("UIScale", {}, tapa) }
	local function ajustar()
		local cam = workspace.CurrentCamera
		if cam then
			for _, e in escalas do
				e.Scale = math.clamp(math.min(cam.ViewportSize.X / 1280, cam.ViewportSize.Y / 720), 0.6, 1.6)
			end
		end
	end
	ajustar()
	workspace.CurrentCamera:GetPropertyChangedSignal("ViewportSize"):Connect(ajustar)
	local juego = nil

	-- Ventana con título, degradado y botón de cerrar.
	local function ventana(ancho: number, alto: number, titulo: string): (Frame, TextLabel, () -> (), (boolean) -> (), UIGradient)
		local p = n("Frame", { AnchorPoint = Vector2.new(0.5, 0.5), Position = UDim2.fromScale(0.5, 0.47), Size = UDim2.fromOffset(ancho, alto), BackgroundColor3 = BLANCO, Visible = false, ZIndex = 10 }, pantalla)
		redondo(p, 26)
		grad(p, FONDO2, FONDO)
		local b = borde(p, BLANCO, 4)
		local g = grad(b, MORADO, ROSA, 30)
		local s = n("UIScale", {}, p)
		local cab = n("Frame", { AnchorPoint = Vector2.new(0.5, 0.5), Position = UDim2.new(0.5, 0, 0, 0), Size = UDim2.new(0.82, 0, 0, 58), BackgroundColor3 = BLANCO, ZIndex = 11 }, p)
		redondo(cab, 18)
		borde(cab, BLANCO, 3)
		local gc = grad(cab, MORADO, ROSA, 0)
		local t = texto({ Size = UDim2.new(1, -20, 1, -10), Position = UDim2.fromOffset(10, 5), Text = titulo, FontFace = TITULO, TextScaled = true, ZIndex = 12 }, cab)
		borde(t, FONDO, 3, true)
		local function ver(si: boolean)
			if si and not p.Visible then
				p.Visible = true
				s.Scale = 0.5
				tw(s, 0.35, { Scale = 1 }, E.Back)
			elseif not si and p.Visible then
				tw(s, 0.15, { Scale = 0.5 }, E.Back, Enum.EasingDirection.In)
				task.delay(0.15, function()
					p.Visible = false
				end)
			end
		end
		local x = n("TextButton", { AnchorPoint = Vector2.new(0.5, 0.5), Position = UDim2.new(1, -6, 0, 6), Size = UDim2.fromOffset(48, 48), BackgroundColor3 = ROJO, FontFace = TITULO, TextSize = 26, TextColor3 = BLANCO, Text = "X", ZIndex = 13 }, p)
		redondo(x, 16)
		borde(x, BLANCO, 3)
		vivo(x, function()
			ver(false)
		end)
		return p, t, function()
			ver(not p.Visible)
		end, ver, gc
	end
	local function boton(padre: Instance, props: any, a: Color3, b: Color3, alPulsar: () -> ()): TextButton
		local o = n("TextButton", { BackgroundColor3 = BLANCO, FontFace = TITULO, TextSize = 26, TextColor3 = BLANCO, ZIndex = 11 }, nil)
		for k, v in props do
			o[k] = v
		end
		redondo(o, 16)
		grad(o, a, b)
		borde(texto({ Size = UDim2.fromScale(1, 1), Text = o.Text, TextSize = o.TextSize, FontFace = TITULO, ZIndex = 12 }, o), FONDO, 3, true)
		o.Text = "" -- el degradado del botón oscurecía la letra: va en su propia etiqueta
		o.Parent = padre
		vivo(o, alPulsar)
		return o
	end

	-- ───────── Código
	local panel, _, alternarCodigo, verCodigo, gradCodigo = ventana(500, 336, "CONECTA TU LIVETOK")
	local pasos = texto({ Size = UDim2.new(1, -60, 0, 66), Position = UDim2.fromOffset(30, 42), Text = "", TextSize = 19, FontFace = FINO, TextColor3 = SUAVE, RichText = true, ZIndex = 11 }, panel)
	local caja = n("TextBox", { Size = UDim2.new(1, -60, 0, 66), Position = UDim2.fromOffset(30, 114), BackgroundColor3 = C(15, 10, 30), FontFace = TITULO, TextSize = 36, TextColor3 = BLANCO, PlaceholderColor3 = C(98, 84, 140), Text = "", ClearTextOnFocus = false, ZIndex = 11 }, panel)
	redondo(caja, 16)
	local bordeCaja = borde(caja, MORADO, 3)
	local estado = texto({ Size = UDim2.new(1, -40, 0, 48), Position = UDim2.fromOffset(20, 184), Text = "", TextSize = 19, ZIndex = 11 }, panel)
	local function mandar()
		local c = string.upper((string.gsub(caja.Text, "[%s%-]", "")))
		if #c == 9 then
			caja.Text = string.sub(c, 1, 1) .. "-" .. string.sub(c, 2)
		end
		if #c ~= 9 and #c ~= 8 then
			ui.conexion({ estado = "corto" })
			return
		end
		ctx.conectar(c)
	end
	boton(panel, { Size = UDim2.new(0.56, -34, 0, 60), Position = UDim2.fromOffset(30, 246), Text = "CONECTAR" }, C(110, 240, 140), C(24, 170, 90), mandar)
	boton(panel, { Size = UDim2.new(0.44, -34, 0, 60), Position = UDim2.new(0.56, 6, 0, 246), Text = "SIN CONECTAR", TextSize = 20 }, C(120, 108, 170), C(74, 62, 122), function()
		verCodigo(false)
	end)
	caja.FocusLost:Connect(function(enter)
		if enter then
			mandar()
		end
	end)

	-- ───────── Ajustes
	local ajustes, _, alternarAjustes = ventana(500, 350, "AJUSTES")
	texto({ Size = UDim2.new(1, -60, 0, 26), Position = UDim2.fromOffset(30, 44), Text = "Calidad gráfica", TextSize = 21, TextXAlignment = Enum.TextXAlignment.Left, ZIndex = 11 }, ajustes)
	local modos = {}
	local nota = texto({ Size = UDim2.new(1, -60, 0, 24), Position = UDim2.fromOffset(30, 130), Text = "", TextSize = 16, FontFace = FINO, TextColor3 = SUAVE, TextXAlignment = Enum.TextXAlignment.Left, ZIndex = 11 }, ajustes)
	local NOM = { "bajo", "medio", "alto" }
	local function pintarModos()
		for k, b in modos do
			b.BackgroundColor3 = if Calidad.modo == k then MORADO else C(58, 46, 98)
			b.UIStroke.Transparency = if Calidad.modo == k then 0 else 1
		end
		nota.Text = if Calidad.modo == "auto" then "Automática: ahora en " .. NOM[Calidad.nivel] .. ". Baja sola si el juego va lento." elseif Calidad.modo == "bajo" then "Para equipos modestos: menos adornos y sin sombras." else "Se queda fija en " .. Calidad.modo .. "."
	end
	for i, d in { { "auto", "AUTO" }, { "bajo", "BAJA" }, { "medio", "MEDIA" }, { "alto", "ALTA" } } do
		local b = n("TextButton", { Size = UDim2.fromOffset(102, 48), Position = UDim2.fromOffset(30 + (i - 1) * 112, 76), FontFace = TITULO, TextSize = 20, TextColor3 = BLANCO, Text = d[2], ZIndex = 11 }, ajustes)
		redondo(b, 14)
		borde(b, BLANCO, 3)
		modos[d[1]] = b
		vivo(b, function()
			Calidad.poner(d[1])
			pintarModos()
		end)
	end
	Calidad.alCambiar(pintarModos)
	local function interruptor(y: number, nombre: string, valor: boolean, f: (boolean) -> ())
		texto({ Size = UDim2.new(1, -150, 0, 44), Position = UDim2.fromOffset(30, y), Text = nombre, TextSize = 21, TextXAlignment = Enum.TextXAlignment.Left, ZIndex = 11 }, ajustes)
		local b = n("TextButton", { AnchorPoint = Vector2.new(1, 0), Position = UDim2.new(1, -30, 0, y + 2), Size = UDim2.fromOffset(84, 40), Text = "", BackgroundColor3 = VERDE, ZIndex = 11 }, ajustes)
		redondo(b, 20)
		local bola = n("Frame", { Size = UDim2.fromOffset(32, 32), Position = UDim2.fromOffset(48, 4), BackgroundColor3 = BLANCO, ZIndex = 12 }, b)
		redondo(bola, 16)
		local function pinta()
			tw(b, 0.15, { BackgroundColor3 = if valor then VERDE else GRIS })
			tw(bola, 0.2, { Position = UDim2.fromOffset(if valor then 48 else 4, 4) }, E.Back)
		end
		pinta()
		vivo(b, function()
			valor = not valor
			pinta()
			f(valor)
		end)
	end
	interruptor(166, "Sonido", true, function(v)
		Fx.sonidoActivo = v
	end)
	interruptor(218, "Presentación de los poderes", true, function(v)
		Cine.activo = v
	end)
	texto({ Size = UDim2.new(1, -60, 0, 50), Position = UDim2.fromOffset(30, 276), Text = "Sin presentación, los poderes salen más rápido y con menos efectos en pantalla.", TextSize = 16, FontFace = FINO, TextColor3 = SUAVE, TextXAlignment = Enum.TextXAlignment.Left, ZIndex = 11 }, ajustes)

	-- ───────── Botones de la izquierda
	local lado = n("Frame", { AnchorPoint = Vector2.new(0, 0.5), Position = UDim2.new(0, 16, 0.5, 0), Size = UDim2.fromOffset(78, 300), BackgroundTransparency = 1 }, pantalla)
	n("UIListLayout", { Padding = UDim.new(0, 14), VerticalAlignment = Enum.VerticalAlignment.Center, SortOrder = Enum.SortOrder.LayoutOrder }, lado)
	local function lateral(orden: number, icono: string, nombre: string, a: Color3, b: Color3, f: () -> ()): TextButton
		local o = n("TextButton", { Size = UDim2.fromOffset(78, 78), BackgroundColor3 = BLANCO, Text = "", LayoutOrder = orden }, lado)
		redondo(o, 22)
		borde(o, BLANCO, 3)
		grad(o, a, b, 60)
		texto({ Size = UDim2.new(1, 0, 0, 46), Position = UDim2.fromOffset(0, 5), Text = icono, TextSize = 34 }, o)
		local t = texto({ Size = UDim2.new(1, 0, 0, 22), Position = UDim2.new(0, 0, 1, -26), Text = nombre, TextSize = 16, FontFace = TITULO }, o)
		borde(t, FONDO, 2.5, true)
		vivo(o, f)
		return o
	end
	local bCodigo = lateral(1, "🔌", "CÓDIGO", C(150, 100, 255), C(96, 44, 214), alternarCodigo)
	local bPlaza = lateral(2, "🏝", "PLAZA", C(70, 210, 255), C(20, 120, 220), ctx.lobby)
	lateral(3, "⚙", "AJUSTES", C(255, 120, 180), C(200, 40, 120), function()
		pintarModos()
		alternarAjustes()
	end)
	bCodigo.Visible, bPlaza.Visible = false, false
	local punto = n("Frame", { AnchorPoint = Vector2.new(1, 0), Position = UDim2.new(1, 5, 0, -5), Size = UDim2.fromOffset(22, 22), BackgroundColor3 = GRIS, ZIndex = 3 }, bCodigo)
	redondo(punto, 11)
	borde(punto, BLANCO, 3)

	-- ───────── Estado de la conexión
	local ultimo = ""
	function ui.conexion(d: any)
		local otro = d.juego and Juegos[d.juego]
		local E1 = {
			conectando = { "Conectando…", AMBAR }, conectado = { "¡Conectado a LiveTok!", VERDE },
			mal = { "Ese código no existe. Cópialo otra vez desde LiveTok.", ROJO }, corto = { "Falta algo: el código es como " .. (juego and juego.letra or "T") .. "-ABCD2345", ROJO },
			otro = { "Este código es para " .. (otro and otro.nombre or "otro juego") .. ". En LiveTok elige " .. (juego and juego.nombre or "este juego") .. " y copia su código.", AMBAR },
			sinletra = { "A ese código le falta la letra del juego. Cópialo otra vez desde LiveTok.", AMBAR },
			reintentando = { "Se cortó la conexión. Reintentando…", AMBAR }, desconectado = { "", GRIS },
			cambiado = { "En LiveTok está elegido " .. (otro and otro.nombre or "otro juego") .. ". Elige " .. (juego and juego.nombre or "este juego") .. " para seguir.", AMBAR },
		}
		local e = E1[d.estado] or E1.desconectado
		estado.Text, estado.TextColor3 = e[1], e[2]
		punto.BackgroundColor3 = e[2]
		if d.estado == "conectado" then
			if type(d.codigo) == "string" then
				caja.Text = d.codigo
			end
			bordeCaja.Color = VERDE
			if ultimo ~= "conectado" then
				Fx.sonido("control")
				ui.aviso("¡Conectado a LiveTok!")
				task.delay(0.9, function()
					verCodigo(false)
				end)
			end
		elseif d.estado == "mal" or d.estado == "otro" or d.estado == "sinletra" or d.estado == "corto" then
			bordeCaja.Color = e[2]
			Fx.sonido("malo")
			verCodigo(true)
			local p0 = UDim2.fromOffset(30, 114)
			for i = 1, 6 do
				task.delay(i * 0.045, function()
					caja.Position = p0 + UDim2.fromOffset(if i == 6 then 0 elseif i % 2 == 0 then 9 else -9, 0)
				end)
			end
		elseif d.estado == "cambiado" and ultimo ~= "cambiado" then
			verCodigo(true)
		end
		ultimo = d.estado
	end
	function ui.pedirCodigo()
		verCodigo(true)
	end

	-- ───────── Progreso (arriba)
	local barra = n("Frame", { AnchorPoint = Vector2.new(0.5, 0), Position = UDim2.new(0.5, 0, 0, 14), Size = UDim2.fromOffset(470, 40), BackgroundColor3 = FONDO, Visible = false }, pantalla)
	redondo(barra, 20)
	borde(barra, BLANCO, 3)
	local relleno = n("Frame", { Size = UDim2.new(0, 0, 1, -8), Position = UDim2.fromOffset(4, 4), BackgroundColor3 = BLANCO }, barra)
	redondo(relleno, 16)
	local gRelleno = grad(relleno, MORADO, ROSA, 0)
	local brillo = n("Frame", { Size = UDim2.new(1, -16, 0, 6), Position = UDim2.fromOffset(8, 5), BackgroundColor3 = BLANCO, BackgroundTransparency = 0.65 }, relleno)
	redondo(brillo, 3)
	local numero = texto({ Size = UDim2.fromScale(1, 1), Text = "", TextSize = 24, FontFace = TITULO, ZIndex = 3 }, barra)
	borde(numero, FONDO, 3, true)
	local icono = n("Frame", { AnchorPoint = Vector2.new(0.5, 0.5), Position = UDim2.new(0, 0, 0.5, 0), Size = UDim2.fromOffset(60, 60), BackgroundColor3 = BLANCO, ZIndex = 4 }, barra)
	redondo(icono, 30)
	borde(icono, BLANCO, 3)
	local gIcono = grad(icono, MORADO, ROSA)
	local letraIcono = texto({ Size = UDim2.fromScale(1, 1), Text = "", TextSize = 34, ZIndex = 5 }, icono)
	local copa = texto({ Position = UDim2.new(1, 14, 0, 0), Size = UDim2.fromOffset(110, 40), Text = "🏆 0", TextSize = 26, FontFace = TITULO, TextXAlignment = Enum.TextXAlignment.Left }, barra)
	borde(copa, FONDO, 3, true)
	local ficha = texto({ AnchorPoint = Vector2.new(0.5, 0), Position = UDim2.new(0.5, 0, 1, 7), Size = UDim2.fromOffset(330, 26), Text = "", TextSize = 18, BackgroundTransparency = 1 }, barra)
	borde(ficha, FONDO, 2.5, true)
	local pulso = n("UIScale", {}, numero)
	local anterior = 0
	function ui.progreso(paso: number, total: number)
		numero.Text = paso .. " / " .. total .. (if juego and juego.unidad == "segundos" then " s" else "")
		tw(relleno, 0.25, { Size = UDim2.new(math.clamp(paso / total, 0.03, 1), -8, 1, -8) })
		if math.abs(paso - anterior) > 1 then
			pulso.Scale = 1.35
			tw(pulso, 0.35, { Scale = 1 }, E.Back)
		end
		anterior = paso
	end
	function ui.estado(t: string)
		ficha.Text = t
	end
	function ui.mapa(id: string?)
		juego = if id then Juegos[id] else nil
		barra.Visible, bPlaza.Visible, bCodigo.Visible = juego ~= nil, juego ~= nil, juego ~= nil
		ficha.Text, copa.Text = "", "🏆 0"
		verCodigo(false)
		ui.final(nil)
		caja.Text, estado.Text, ultimo = "", "", ""
		bordeCaja.Color, punto.BackgroundColor3 = MORADO, GRIS
		if juego then
			for _, g in { gRelleno, gIcono, gradCodigo } do
				g.Color = ColorSequence.new(juego.color, juego.color2)
			end
			letraIcono.Text = juego.icono
			caja.PlaceholderText = juego.letra .. "-ABCD2345"
			pasos.Text = 'En LiveTok abre <b>Roblox</b>, elige <font color="#FFE25C"><b>' .. juego.nombre .. "</b></font>, copia el código y pégalo aquí."
		end
	end

	-- ───────── Mensajes del centro
	local centro = texto({ AnchorPoint = Vector2.new(0.5, 0), Position = UDim2.new(0.5, 0, 0, 96), Size = UDim2.fromOffset(820, 44), Text = "", TextSize = 32, FontFace = TITULO, TextTransparency = 1 }, pantalla)
	local bCentro = n("UIStroke", { Color = FONDO, Thickness = 3.5, Transparency = 1 }, centro)
	local eCentro = n("UIScale", {}, centro)
	local turno = 0
	function ui.aviso(t: string)
		turno += 1
		local mio = turno
		centro.Text, centro.TextTransparency, bCentro.Transparency, eCentro.Scale = t, 0, 0, 0.6
		tw(eCentro, 0.35, { Scale = 1 }, E.Back)
		task.delay(2.4, function()
			if turno == mio then
				tw(centro, 0.4, { TextTransparency = 1 })
				tw(bCentro, 0.4, { Transparency = 1 })
			end
		end)
	end
	-- «+10 s» flotante
	function ui.cambio(t: string, bueno: boolean)
		local g = texto({ AnchorPoint = Vector2.new(0.5, 0.5), Position = UDim2.new(0.5, 0, 0.3, 0), Size = UDim2.fromOffset(400, 70), Text = t, TextSize = 60, FontFace = TITULO, TextColor3 = if bueno then C(130, 255, 160) else C(255, 110, 120), ZIndex = 6 }, pantalla)
		local s = borde(g, FONDO, 4, true)
		local e = n("UIScale", { Scale = 0.3 }, g)
		tw(e, 0.3, { Scale = 1 }, E.Back)
		tw(g, 1.3, { Position = UDim2.new(0.5, 0, 0.17, 0), TextTransparency = 1 }, E.Quad, Enum.EasingDirection.In)
		tw(s, 1.3, { Transparency = 1 }, E.Quad, Enum.EasingDirection.In)
		task.delay(1.35, g.Destroy, g)
	end
	-- Nombre de la zona, grande y con línea.
	local zonaVista: Frame? = nil
	function ui.zona(nombre: string)
		if zonaVista then
			zonaVista:Destroy()
		end
		local g = n("Frame", { AnchorPoint = Vector2.new(0.5, 0.5), Position = UDim2.fromScale(0.5, 0.26), Size = UDim2.fromOffset(600, 90), BackgroundTransparency = 1 }, pantalla)
		zonaVista = g
		local t = texto({ Size = UDim2.new(1, 0, 0, 66), Text = string.upper(nombre), TextSize = 62, FontFace = Font.fromEnum(Enum.Font.Bangers), TextTransparency = 1 }, g)
		local s = n("UIStroke", { Color = FONDO, Thickness = 4, Transparency = 1 }, t)
		local l = n("Frame", { AnchorPoint = Vector2.new(0.5, 0), Position = UDim2.new(0.5, 0, 0, 74), Size = UDim2.fromOffset(0, 5), BackgroundColor3 = if juego then juego.color2 else CIAN, BorderSizePixel = 0 }, g)
		redondo(l, 3)
		tw(t, 0.4, { TextTransparency = 0 })
		tw(s, 0.4, { Transparency = 0 })
		tw(l, 0.6, { Size = UDim2.fromOffset(320, 5) }, E.Quint)
		task.delay(1.9, function()
			tw(t, 0.4, { TextTransparency = 1 })
			tw(s, 0.4, { Transparency = 1 })
			tw(l, 0.4, { Size = UDim2.fromOffset(0, 5) })
			task.wait(0.45)
			g:Destroy()
		end)
	end

	-- ───────── Avisos de los espectadores (derecha)
	local avisos = n("Frame", { AnchorPoint = Vector2.new(1, 0.5), Position = UDim2.new(1, -16, 0.5, 0), Size = UDim2.fromOffset(340, 440), BackgroundTransparency = 1 }, pantalla)
	n("UIListLayout", { Padding = UDim.new(0, 9), VerticalAlignment = Enum.VerticalAlignment.Bottom, HorizontalAlignment = Enum.HorizontalAlignment.Right, SortOrder = Enum.SortOrder.LayoutOrder }, avisos)
	local orden, filas = 0, {}
	function ui.evento(ic: string, quien: string, que: string, mala: boolean, bloqueada: boolean)
		orden += 1
		while #filas >= 5 do
			table.remove(filas, 1):Destroy()
		end
		local col = if bloqueada then CIAN elseif mala then ROJO else VERDE
		local hueco = n("Frame", { Size = UDim2.fromOffset(330, 64), BackgroundTransparency = 1, LayoutOrder = orden }, avisos)
		local f = n("Frame", { Size = UDim2.fromScale(1, 1), Position = UDim2.fromScale(1.2, 0), BackgroundColor3 = BLANCO, BackgroundTransparency = 0.08 }, hueco)
		redondo(f, 18)
		grad(f, FONDO, FONDO:Lerp(col, 0.38), 0)
		borde(f, col, 2.5)
		local q = n("Frame", { Size = UDim2.fromOffset(50, 50), Position = UDim2.fromOffset(7, 7), BackgroundColor3 = col:Lerp(BLANCO, 0.55), BackgroundTransparency = 0.1 }, f)
		redondo(q, 14)
		texto({ Size = UDim2.fromScale(1, 1), Text = if bloqueada then "🛡" else ic, TextSize = 32 }, q)
		texto({ Position = UDim2.fromOffset(66, 8), Size = UDim2.new(1, -76, 0, 26), Text = quien, TextSize = 21, TextXAlignment = Enum.TextXAlignment.Left, TextTruncate = Enum.TextTruncate.AtEnd, TextWrapped = false }, f)
		texto({ Position = UDim2.fromOffset(66, 33), Size = UDim2.new(1, -76, 0, 22), Text = if bloqueada then "bloqueado por tu escudo" else que, TextSize = 20, FontFace = FINO, TextColor3 = BLANCO, TextXAlignment = Enum.TextXAlignment.Left, TextTruncate = Enum.TextTruncate.AtEnd, TextWrapped = false }, f)
		tw(f, 0.4, { Position = UDim2.fromScale(0, 0) }, E.Back)
		table.insert(filas, hueco)
		task.delay(5, function()
			local i = table.find(filas, hueco)
			if i then
				tw(f, 0.25, { Position = UDim2.fromScale(1.2, 0) }, E.Quad, Enum.EasingDirection.In)
				task.wait(0.25)
				i = table.find(filas, hueco)
				if i then
					table.remove(filas, i)
					hueco:Destroy()
				end
			end
		end)
	end

	-- ───────── Efectos activos (abajo)
	local activos = n("Frame", { AnchorPoint = Vector2.new(0.5, 1), Position = UDim2.new(0.5, 0, 1, -18), Size = UDim2.fromOffset(900, 46), BackgroundTransparency = 1 }, pantalla)
	n("UIListLayout", { FillDirection = Enum.FillDirection.Horizontal, HorizontalAlignment = Enum.HorizontalAlignment.Center, Padding = UDim.new(0, 10) }, activos)
	local fichas = {}
	function ui.activos(lista: { [string]: string })
		for k, f in fichas do
			if not lista[k] then
				f:Destroy()
				fichas[k] = nil
			end
		end
		for k, t in lista do
			local f = fichas[k]
			if not f then
				f = texto({ Size = UDim2.fromOffset(124, 50), BackgroundTransparency = 0.05, BackgroundColor3 = C(92, 66, 168), TextSize = 26 }, activos)
				redondo(f, 22)
				borde(f, C(150, 120, 240), 2.5)
				local s = n("UIScale", { Scale = 0.3 }, f)
				tw(s, 0.3, { Scale = 1 }, E.Back)
				fichas[k] = f
			end
			if f.Text ~= t then
				f.Text = t
			end
		end
	end

	function ui.victoria(cuantas: number, t: string)
		copa.Text = "🏆 " .. cuantas
		Fx.sonido("victoria")
		Fx.sonido("aplausos")
		local g = n("Frame", { Size = UDim2.fromScale(1, 1), BackgroundTransparency = 1, ZIndex = 20 }, pantalla)
		local sello = n("ImageLabel", { AnchorPoint = Vector2.new(0.5, 0.5), Position = UDim2.fromScale(0.5, 0.42), Size = UDim2.fromOffset(520, 520), BackgroundTransparency = 1, Image = Kit.tex.sello, ImageColor3 = AMBAR, ImageTransparency = 0.45, ZIndex = 20 }, g)
		local l = texto({ AnchorPoint = Vector2.new(0.5, 0.5), Position = UDim2.fromScale(0.5, 0.42), Size = UDim2.fromOffset(1000, 130), Text = t, TextSize = 92, FontFace = TITULO, ZIndex = 21 }, g)
		grad(l, C(255, 250, 190), C(255, 176, 40))
		n("UIStroke", { Color = C(90, 30, 0), Thickness = 7 }, l)
		local s = n("UIScale", { Scale = 0.1 }, g)
		tw(s, 0.6, { Scale = 1 }, E.Back)
		tw(sello, 5, { Rotation = 160 }, E.Linear)
		task.delay(4.6, function()
			tw(s, 0.25, { Scale = 0.1 }, E.Back, Enum.EasingDirection.In)
			task.wait(0.26)
			g:Destroy()
		end)
	end

	-- ───────── Cuenta atrás del portal
	local cuenta = n("Frame", { AnchorPoint = Vector2.new(0.5, 0.5), Position = UDim2.fromScale(0.5, 0.44), Size = UDim2.fromOffset(420, 420), BackgroundTransparency = 1, Visible = false, ZIndex = 15 }, pantalla)
	local anillo = n("ImageLabel", { AnchorPoint = Vector2.new(0.5, 0.5), Position = UDim2.fromScale(0.5, 0.5), Size = UDim2.fromScale(1, 1), BackgroundTransparency = 1, Image = Kit.tex.sello, ZIndex = 15 }, cuenta)
	local halo = n("ImageLabel", { AnchorPoint = Vector2.new(0.5, 0.5), Position = UDim2.fromScale(0.5, 0.5), Size = UDim2.fromScale(0.9, 0.9), BackgroundTransparency = 1, Image = Kit.tex.brillo, ImageTransparency = 0.35, ZIndex = 14 }, cuenta)
	local cifra = texto({ AnchorPoint = Vector2.new(0.5, 0.5), Position = UDim2.fromScale(0.5, 0.5), Size = UDim2.fromScale(0.5, 0.35), Text = "5", TextSize = 100, FontFace = TITULO, ZIndex = 17 }, cuenta)
	n("UIStroke", { Color = FONDO, Thickness = 9 }, cifra)
	local eCifra = n("UIScale", { Scale = 2 }, cifra) -- la letra no pasa de 100: se agranda así
	local rotulo = texto({ AnchorPoint = Vector2.new(0.5, 1), Position = UDim2.fromScale(0.5, -0.01), Size = UDim2.fromOffset(900, 56), Text = "", TextSize = 46, FontFace = TITULO, ZIndex = 17 }, cuenta)
	n("UIStroke", { Color = FONDO, Thickness = 5 }, rotulo)
	local pie = texto({ AnchorPoint = Vector2.new(0.5, 0), Position = UDim2.fromScale(0.5, 1), Size = UDim2.fromOffset(700, 34), Text = "Aléjate del portal para cancelar", TextSize = 24, ZIndex = 17 }, cuenta)
	n("UIStroke", { Color = FONDO, Thickness = 3 }, pie)
	local ultimaCifra = 0
	function ui.cuenta(seg: number?, id: string?)
		if not seg then
			cuenta.Visible, ultimaCifra = false, 0
			return
		end
		local j = Juegos[id]
		cuenta.Visible = true
		anillo.Rotation = os.clock() * 50 % 360
		anillo.ImageColor3, halo.ImageColor3 = j.color2, j.color
		local c = math.ceil(seg)
		if c ~= ultimaCifra and c > 0 then
			ultimaCifra = c
			rotulo.Text = "ENTRANDO A " .. j.titulo
			cifra.Text = tostring(c)
			eCifra.Scale = 3.2
			tw(eCifra, 0.4, { Scale = 2 }, E.Back)
			Fx.sonido("cuenta", nil, if c == 1 then 1.5 else 1)
		end
	end

	-- Cuenta final: 5, 4… 3… 2… 1. El anillo se cierra con cada número.
	local fin = n("Frame", { AnchorPoint = Vector2.new(0.5, 0.5), Position = UDim2.fromScale(0.5, 0.42), Size = UDim2.fromOffset(440, 440), BackgroundTransparency = 1, Visible = false, ZIndex = 16 }, pantalla)
	local finSello = n("ImageLabel", { AnchorPoint = Vector2.new(0.5, 0.5), Position = UDim2.fromScale(0.5, 0.5), Size = UDim2.fromScale(1, 1), BackgroundTransparency = 1, Image = Kit.tex.sello, ImageColor3 = AMBAR, ImageTransparency = 0.25, ZIndex = 16 }, fin)
	local finAro = n("ImageLabel", { AnchorPoint = Vector2.new(0.5, 0.5), Position = UDim2.fromScale(0.5, 0.5), BackgroundTransparency = 1, Image = Kit.tex.aro, ImageColor3 = BLANCO, ZIndex = 16 }, fin)
	local finNum = texto({ AnchorPoint = Vector2.new(0.5, 0.5), Position = UDim2.fromScale(0.5, 0.5), Size = UDim2.fromScale(0.4, 0.3), Text = "", TextSize = 100, FontFace = TITULO, ZIndex = 18 }, fin)
	n("UIStroke", { Color = C(90, 30, 0), Thickness = 11 }, finNum)
	local finGrad = grad(finNum, C(255, 250, 190), C(255, 176, 40))
	local finEsc = n("UIScale", {}, finNum)
	local finTit = texto({ AnchorPoint = Vector2.new(0.5, 0), Position = UDim2.fromScale(0.5, 0.98), Size = UDim2.fromOffset(900, 64), Text = "¡AGUANTA PARA GANAR!", TextSize = 50, FontFace = TITULO, ZIndex = 18 }, fin)
	n("UIStroke", { Color = FONDO, Thickness = 5 }, finTit)
	function ui.final(num: number?, dura: number?)
		fin.Visible = num ~= nil
		if not num then
			return
		end
		local lento = num <= 3
		finNum.Text = tostring(num)
		finGrad.Color = if lento then ColorSequence.new(C(255, 220, 150), C(255, 70, 50)) else ColorSequence.new(C(255, 250, 190), C(255, 176, 40))
		finSello.ImageColor3 = if lento then C(255, 90, 60) else AMBAR
		finSello.Rotation = 0
		tw(finSello, dura or 1, { Rotation = 90 }, E.Linear)
		finEsc.Scale = if lento then 5.5 else 3.6
		tw(finEsc, if lento then 0.55 else 0.35, { Scale = if lento then 2.7 else 2 }, E.Back)
		finAro.Size, finAro.ImageTransparency = UDim2.fromScale(1.7, 1.7), 0.1
		tw(finAro, dura or 1, { Size = UDim2.fromScale(0.5, 0.5), ImageTransparency = 0.7 }, E.Linear)
	end

	-- ───────── Cortina de carga
	local cortina = n("Frame", { Size = UDim2.fromScale(2.2, 2.2), Position = UDim2.fromScale(-0.1, -2.4), BackgroundColor3 = BLANCO, BorderSizePixel = 0, Visible = false, ZIndex = 1 }, tapa)
	local gCortina = grad(cortina, FONDO2, FONDO, 45)
	n("ImageLabel", { Size = UDim2.fromScale(1, 1), BackgroundTransparency = 1, Image = Kit.tex.trama, ImageTransparency = 0.93, ScaleType = Enum.ScaleType.Tile, TileSize = UDim2.fromOffset(120, 120), ZIndex = 2 }, cortina)
	local dentro = n("Frame", { AnchorPoint = Vector2.new(0.5, 0.5), Position = UDim2.fromScale(0.5, 0.5), Size = UDim2.fromOffset(1000, 420), BackgroundTransparency = 1, ZIndex = 5, Visible = false }, tapa)
	local giro = n("ImageLabel", { AnchorPoint = Vector2.new(0.5, 0.5), Position = UDim2.fromScale(0.5, 0.24), Size = UDim2.fromOffset(230, 230), BackgroundTransparency = 1, Image = Kit.tex.sello, ZIndex = 5 }, dentro)
	local iconoC = texto({ AnchorPoint = Vector2.new(0.5, 0.5), Position = UDim2.fromScale(0.5, 0.24), Size = UDim2.fromOffset(120, 120), TextSize = 80, Text = "", ZIndex = 6 }, dentro)
	local tituloC = texto({ AnchorPoint = Vector2.new(0.5, 0), Position = UDim2.fromScale(0.5, 0.56), Size = UDim2.fromOffset(1000, 90), TextSize = 78, FontFace = TITULO, Text = "", ZIndex = 6 }, dentro)
	n("UIStroke", { Color = FONDO, Thickness = 6 }, tituloC)
	local gTitulo = grad(tituloC, BLANCO, CIAN)
	local pistaC = texto({ AnchorPoint = Vector2.new(0.5, 0), Position = UDim2.fromScale(0.5, 0.8), Size = UDim2.fromOffset(860, 60), TextSize = 26, TextColor3 = SUAVE, Text = "", ZIndex = 6 }, dentro)
	RunService.RenderStepped:Connect(function(dt)
		if dentro.Visible then
			giro.Rotation += dt * 90
		end
	end)
	function ui.cortina(si: boolean, id: string?)
		if si then
			local j = if id then Juegos[id] else nil
			local a, b = if j then j.color else MORADO, if j then j.color2 else CIAN
			gCortina.Color = ColorSequence.new(FONDO2:Lerp(a, 0.3), FONDO)
			gTitulo.Color = ColorSequence.new(BLANCO, b)
			giro.ImageColor3 = b
			iconoC.Text = if j then j.icono else "🏝"
			tituloC.Text = if j then j.titulo else "LA PLAZA"
			pistaC.Text = if j then j.pista else "Elige otro portal"
			cortina.Visible = true
			cortina.Position = UDim2.fromScale(-0.1, -2.4)
			tw(cortina, 0.35, { Position = UDim2.fromScale(-0.1, -0.1) }, E.Quint)
			task.wait(0.3)
			dentro.Visible = true
		else
			dentro.Visible = false
			tw(cortina, 0.45, { Position = UDim2.fromScale(-0.1, 2.4) }, E.Quint, Enum.EasingDirection.In)
			task.delay(0.46, function()
				cortina.Visible = false
			end)
		end
	end
	return ui
end

return Interfaz
