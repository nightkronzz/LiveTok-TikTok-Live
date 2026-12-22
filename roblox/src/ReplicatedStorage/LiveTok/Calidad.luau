--!nonstrict
-- Calidad gráfica: 1 Bajo, 2 Medio, 3 Alto. En «Auto» baja sola si el equipo no llega a buenos cuadros por segundo.
local RunService = game:GetService("RunService")
local Lighting = game:GetService("Lighting")
local Workspace = game:GetService("Workspace")
local UserInputService = game:GetService("UserInputService")

local Calidad = { modo = "auto", nivel = 3, particulas = 1, fps = 60, sueltos = 60 }
local NOMBRES = { "bajo", "medio", "alto" }
local FACTOR = { 0.3, 0.65, 1 }
local SUELTOS = { 18, 36, 60 }
local adornos = {} :: { [Instance]: { n: number, p: Instance } }
local avisos = {}

local function visible(i: Instance, d: any)
	local debe = d.n <= Calidad.nivel
	if debe and i.Parent == nil then
		pcall(function()
			i.Parent = d.p
		end)
	elseif not debe and i.Parent ~= nil then
		i.Parent = nil
	end
end

-- Un adorno solo se ve desde ese nivel de calidad.
function Calidad.adorno(i: Instance, nivel: number)
	local d = { n = nivel, p = i.Parent }
	adornos[i] = d
	visible(i, d)
end
function Calidad.olvidar(padre: Instance)
	for i, d in adornos do
		if d.p == padre or d.p:IsDescendantOf(padre) then
			if i.Parent == nil then
				i:Destroy()
			end
			adornos[i] = nil
		end
	end
end
function Calidad.alCambiar(f: () -> ())
	table.insert(avisos, f)
end

local function aplicar()
	local n = Calidad.nivel
	Calidad.particulas = FACTOR[n]
	Calidad.sueltos = SUELTOS[n]
	Lighting.GlobalShadows = n == 3
	for _, e in Lighting:GetChildren() do
		if e:IsA("BloomEffect") then
			e.Enabled = n >= 2
		elseif e:IsA("SunRaysEffect") then
			e.Enabled = n == 3
		end
	end
	local T = Workspace.Terrain
	T.WaterWaveSize = if n == 1 then 0 else 0.12
	T.WaterReflectance = if n == 3 then 0.35 else 0.05
	for i, d in adornos do
		visible(i, d)
	end
	for _, f in avisos do
		task.spawn(f)
	end
end

function Calidad.poner(modo: string)
	Calidad.modo = modo
	local n = table.find(NOMBRES, modo)
	if n then
		Calidad.nivel = n
	else
		Calidad.nivel = if UserInputService.TouchEnabled and not UserInputService.KeyboardEnabled then 2 else 3
	end
	aplicar()
end

function Calidad.iniciar()
	Calidad.poner("auto")
	local cuadros, t0, malos = 0, os.clock(), 0
	RunService.RenderStepped:Connect(function()
		cuadros += 1
		local dt = os.clock() - t0
		if dt < 2 then
			return
		end
		Calidad.fps = cuadros / dt
		cuadros, t0 = 0, os.clock()
		if Calidad.modo ~= "auto" or Calidad.nivel == 1 then
			return
		end
		-- Tres mediciones malas seguidas (6 s): baja un nivel. No vuelve a subir sola, para que no parpadee.
		malos = if Calidad.fps < 32 then malos + 1 else 0
		if malos >= 3 then
			malos = 0
			Calidad.nivel -= 1
			aplicar()
		end
	end)
end

return Calidad
