--!nonstrict
-- Cinemáticas de pantalla: faja con el nombre de la técnica, líneas de velocidad, destellos, temblor y golpe de cámara.
local Players = game:GetService("Players")
local RunService = game:GetService("RunService")
local TweenService = game:GetService("TweenService")
local Workspace = game:GetService("Workspace")
local Lighting = game:GetService("Lighting")

local Kit = require(script.Parent:WaitForChild("Kit"))
local Cine = { activo = true }

local function n(clase: string, props: any, padre: Instance?): any
	local o = Instance.new(clase)
	for k, v in props do
		o[k] = v
	end
	o.Parent = padre
	return o
end
local function tw(o: Instance, t: number, props: any, estilo: any?, dir: any?)
	local w = TweenService:Create(o, TweenInfo.new(t, estilo or Enum.EasingStyle.Quad, dir or Enum.EasingDirection.Out), props)
	w:Play()
	return w
end

local gui = n("ScreenGui", { Name = "Cine", ResetOnSpawn = false, IgnoreGuiInset = true, DisplayOrder = 5, ZIndexBehavior = Enum.ZIndexBehavior.Sibling }, Players.LocalPlayer:WaitForChild("PlayerGui"))
local lineas = n("ImageLabel", { Size = UDim2.fromScale(1.35, 1.35), SizeConstraint = Enum.SizeConstraint.RelativeXX, Position = UDim2.fromScale(0.5, 0.5), AnchorPoint = Vector2.new(0.5, 0.5), BackgroundTransparency = 1, Image = Kit.tex.lineas, ImageTransparency = 1, Visible = false, ZIndex = 1 }, gui)
local vineta = n("ImageLabel", { Size = UDim2.fromScale(1, 1), BackgroundTransparency = 1, Image = Kit.tex.vineta, ImageTransparency = 1, ZIndex = 1 }, gui)
local flash = n("Frame", { Size = UDim2.fromScale(1, 1), BackgroundColor3 = Color3.new(1, 1, 1), BackgroundTransparency = 1, BorderSizePixel = 0, ZIndex = 8 }, gui)
local espiral = n("ImageLabel", { Size = UDim2.fromScale(1.7, 1.7), SizeConstraint = Enum.SizeConstraint.RelativeXX, Position = UDim2.fromScale(0.5, 0.5), AnchorPoint = Vector2.new(0.5, 0.5), BackgroundTransparency = 1, Image = Kit.tex.vortice, ImageTransparency = 1, Visible = false, ZIndex = 1 }, gui)

-- ───────── Cámara
local trauma, fovExtra = 0, 0
local finLineas = 0
local fovBase = 70
function Cine.sacudir(f: number)
	trauma = math.min(1.5, math.max(trauma, f))
end
function Cine.fov(extra: number)
	fovExtra = extra
end
-- Plano de película: la cámara se pone detrás del jugador y encuadra al atacante. `f` da el punto a mirar.
local plano = nil
function Cine.encuadre(dura: number, f: () -> Vector3, atras: number?, alto: number?, giro: number?)
	if Cine.activo then
		plano = { t0 = os.clock(), dura = dura, f = f, atras = atras or 17, alto = alto or 5, giro = giro or 0 }
	end
end
local rayo = RaycastParams.new()
rayo.FilterType = Enum.RaycastFilterType.Exclude
-- Antes de leer los controles se devuelve la cámara a su sitio: así el temblor y los planos no la dejan girada.
local limpia = nil
RunService:BindToRenderStep("LiveTokCamara0", Enum.RenderPriority.Input.Value - 1, function()
	if limpia then
		Workspace.CurrentCamera.CFrame = limpia
		limpia = nil
	end
end)
RunService:BindToRenderStep("LiveTokCamara", Enum.RenderPriority.Camera.Value + 2, function(dt)
	local cam = Workspace.CurrentCamera
	if trauma > 0.01 or plano then
		limpia = cam.CFrame
	end
	local yo = Players.LocalPlayer.Character
	local raiz = yo and yo:FindFirstChild("HumanoidRootPart")
	if plano and raiz then
		local t = os.clock() - plano.t0
		if t >= plano.dura then
			plano = nil
		else
			local w = math.clamp(t / 0.35, 0, 1) * math.clamp((plano.dura - t) / 0.45, 0, 1)
			w = w * w * (3 - 2 * w)
			local p, q = raiz.Position, plano.f()
			local d = (p - q) * Vector3.new(1, 0, 1)
			d = if d.Magnitude > 2 then d.Unit else -cam.CFrame.LookVector * Vector3.new(1, 0, 1)
			d = CFrame.Angles(0, plano.giro, 0) * d
			local v = d * plano.atras + Vector3.new(0, plano.alto, 0)
			rayo.FilterDescendantsInstances = { yo }
			local toca = Workspace:Raycast(p, v, rayo)
			local base = if toca then p + v * math.max(0.2, toca.Distance / v.Magnitude - 0.08) else p + v
			cam.CFrame = cam.CFrame:Lerp(CFrame.lookAt(base, p:Lerp(q, 0.5) + Vector3.new(0, 1.5, 0)), w)
		end
	end
	if trauma > 0.01 then
		local f = trauma * trauma
		local t = os.clock() * 28
		cam.CFrame *= CFrame.new(math.noise(t, 1) * f * 2.4, math.noise(t, 5) * f * 2.4, 0) * CFrame.Angles(math.noise(t, 9) * f * 0.05, 0, math.noise(t, 13) * f * 0.09)
		trauma = math.max(0, trauma - dt * 1.5)
	end
	if math.abs(fovExtra) > 0.05 then
		fovExtra *= math.max(0, 1 - dt * 5)
		cam.FieldOfView = fovBase + fovExtra
	elseif cam.FieldOfView ~= fovBase then
		cam.FieldOfView = fovBase
	end
	if lineas.Visible then
		if os.clock() > finLineas then
			lineas.Visible = false
		else
			lineas.Rotation = math.random(0, 3) * 90 + math.random(-5, 5)
			lineas.ImageTransparency = 0.35 + math.random() * 0.25
		end
	end
	if espiral.Visible then
		espiral.Rotation += dt * 60
	end
end)

function Cine.lineas(dura: number, color: Color3?)
	if Cine.activo then
		lineas.ImageColor3 = color or Color3.new(1, 1, 1)
		lineas.Visible = true
		finLineas = math.max(finLineas, os.clock() + dura)
	end
end
function Cine.destello(color: Color3, dura: number)
	flash.BackgroundColor3 = color
	-- Nunca llega a blanco total: molesta a los ojos y en vivo se ve mal.
	flash.BackgroundTransparency = 0.35
	tw(flash, dura, { BackgroundTransparency = 1 })
end
function Cine.oscurecer(color: Color3, fuerza: number, dura: number)
	vineta.ImageColor3 = color
	tw(vineta, 0.3, { ImageTransparency = 1 - fuerza })
	task.delay(dura, function()
		tw(vineta, 0.6, { ImageTransparency = 1 })
	end)
end
-- Mundo teñido durante un rato (ilusión).
local tinte = n("ColorCorrectionEffect", { Name = "Tinte", Enabled = false }, Lighting)
local turnoTinte = 0
function Cine.tenir(color: Color3, saturacion: number, contraste: number, dura: number, conEspiral: boolean?)
	turnoTinte += 1
	local mio = turnoTinte
	tinte.Enabled = true
	tw(tinte, 0.4, { TintColor = color, Saturation = saturacion, Contrast = contraste })
	if conEspiral then
		espiral.Visible = true
		espiral.ImageColor3 = color
		tw(espiral, 0.6, { ImageTransparency = 0.78 })
	end
	task.delay(dura, function()
		if mio == turnoTinte then
			tw(tinte, 0.5, { TintColor = Color3.new(1, 1, 1), Saturation = 0, Contrast = 0 })
			tw(espiral, 0.5, { ImageTransparency = 1 })
			task.wait(0.5)
			if mio == turnoTinte then
				tinte.Enabled, espiral.Visible = false, false
			end
		end
	end)
end
function Cine.limpiar()
	turnoTinte += 1
	tinte.Enabled, espiral.Visible, lineas.Visible = false, false, false
	vineta.ImageTransparency, flash.BackgroundTransparency = 1, 1
	trauma, fovExtra, plano = 0, 0, nil
end

-- Faja diagonal con el nombre de la técnica. Dura 1,35 s y no bloquea.
function Cine.faja(titulo: string, quien: string, color: Color3, color2: Color3)
	if not Cine.activo then
		return
	end
	local caja = n("Frame", { AnchorPoint = Vector2.new(0.5, 0.5), Position = UDim2.fromScale(-1, 0.37), Size = UDim2.new(1.5, 0, 0.21, 0), Rotation = -5, BackgroundColor3 = Color3.new(1, 1, 1), BorderSizePixel = 0, ZIndex = 3 }, gui)
	n("UIGradient", { Color = ColorSequence.new({ ColorSequenceKeypoint.new(0, color:Lerp(Color3.new(), 0.75)), ColorSequenceKeypoint.new(0.5, color:Lerp(Color3.new(), 0.25)), ColorSequenceKeypoint.new(1, color:Lerp(Color3.new(), 0.75)) }), Transparency = NumberSequence.new({ NumberSequenceKeypoint.new(0, 0.4), NumberSequenceKeypoint.new(0.25, 0.05), NumberSequenceKeypoint.new(0.75, 0.05), NumberSequenceKeypoint.new(1, 0.4) }) }, caja)
	local trama = n("ImageLabel", { Size = UDim2.fromScale(1, 1), BackgroundTransparency = 1, Image = Kit.tex.trama, ImageColor3 = color2, ImageTransparency = 0.8, ScaleType = Enum.ScaleType.Tile, TileSize = UDim2.fromOffset(90, 90), ZIndex = 4 }, caja)
	for _, y in { 0, 1 } do
		local f = n("Frame", { AnchorPoint = Vector2.new(0, y), Position = UDim2.fromScale(0, y), Size = UDim2.new(1, 0, 0.06, 0), BackgroundColor3 = color2, BorderSizePixel = 0, ZIndex = 5 }, caja)
		n("UIGradient", { Transparency = NumberSequence.new({ NumberSequenceKeypoint.new(0, 1), NumberSequenceKeypoint.new(0.3, 0), NumberSequenceKeypoint.new(0.7, 0), NumberSequenceKeypoint.new(1, 1) }) }, f)
	end
	local t = n("TextLabel", { AnchorPoint = Vector2.new(0.5, 0.5), Position = UDim2.fromScale(0.5, 0.6), Size = UDim2.fromScale(0.6, 0.62), BackgroundTransparency = 1, Text = titulo, TextScaled = true, FontFace = Font.fromEnum(Enum.Font.Bangers), TextColor3 = Color3.new(1, 1, 1), ZIndex = 6 }, caja)
	n("UIStroke", { Color = color:Lerp(Color3.new(), 0.7), Thickness = 5 }, t)
	n("UIGradient", { Rotation = 90, Color = ColorSequence.new(Color3.new(1, 1, 1), color2) }, t)
	local esc = n("UIScale", { Scale = 1.7 }, t)
	local q = n("TextLabel", { AnchorPoint = Vector2.new(0.5, 0), Position = UDim2.fromScale(0.5, 0.08), Size = UDim2.fromScale(0.5, 0.24), BackgroundTransparency = 1, Text = quien, TextScaled = true, FontFace = Font.fromEnum(Enum.Font.FredokaOne), TextColor3 = Color3.fromRGB(255, 236, 140), ZIndex = 6 }, caja)
	n("UIStroke", { Color = Color3.fromRGB(20, 12, 36), Thickness = 3 }, q)
	tw(caja, 0.22, { Position = UDim2.fromScale(0.48, 0.37) }, Enum.EasingStyle.Quint)
	tw(esc, 0.3, { Scale = 1 }, Enum.EasingStyle.Back)
	tw(trama, 1.4, { Position = UDim2.fromOffset(60, 0) }, Enum.EasingStyle.Linear)
	Cine.fov(-9)
	task.delay(0.22, function()
		tw(caja, 0.95, { Position = UDim2.fromScale(0.53, 0.37) }, Enum.EasingStyle.Linear)
		task.wait(0.95)
		tw(caja, 0.2, { Position = UDim2.fromScale(2.2, 0.37) }, Enum.EasingStyle.Quint, Enum.EasingDirection.In)
		task.wait(0.22)
		caja:Destroy()
	end)
end

return Cine
