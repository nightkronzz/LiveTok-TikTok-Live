--!nonstrict
-- Ayudantes para construir: modelos propios, piezas, partículas, carteles y terreno. Sirve en servidor y cliente.
local Workspace = game:GetService("Workspace")
local Debris = game:GetService("Debris")

local R = require(script.Parent:WaitForChild("Recursos"))
local Calidad = require(script.Parent:WaitForChild("Calidad"))
local Mallas = script.Parent:WaitForChild("Mallas")
local CENTRO = require(script.Parent:WaitForChild("Centros"))

local Kit = { tex = R.tex, sonidos = R.sonidos }

-- Coloca un modelo: `cf` es el punto de apoyo (la base), no el centro.
function Kit.malla(nombre: string, cf: CFrame, escala: any, props: any): MeshPart
	local base = Mallas:FindFirstChild(nombre)
	local v = if typeof(escala) == "Vector3" then escala else Vector3.one * (escala or 1)
	local p = base:Clone()
	p.Size = base.Size * v
	p.CFrame = cf * CFrame.new(CENTRO[nombre] * v)
	if props then
		for k, x in props do
			if k ~= "Parent" then
				p[k] = x
			end
		end
		p.Parent = props.Parent
	end
	return p
end
-- Desfase del centro de un modelo, para los que se mueven cada cuadro.
function Kit.centro(nombre: string, escala: number?): CFrame
	return CFrame.new(CENTRO[nombre] * (escala or 1))
end

function Kit.pieza(props: any): Part
	local p = Instance.new(props.Clase or "Part")
	p.Anchored = true
	p.TopSurface = Enum.SurfaceType.Smooth
	p.BottomSurface = Enum.SurfaceType.Smooth
	p.Material = Enum.Material.SmoothPlastic
	for k, v in props do
		if k ~= "Parent" and k ~= "Clase" then
			p[k] = v
		end
	end
	p.Parent = props.Parent
	return p
end
-- Pieza solo visual: no choca ni la toca nada.
function Kit.humo(props: any): Part
	props.CanCollide, props.CanTouch, props.CanQuery, props.CastShadow = false, false, false, false
	return Kit.pieza(props)
end

function Kit.sec(v: any): NumberSequence
	if typeof(v) == "NumberSequence" then
		return v
	elseif type(v) == "number" then
		return NumberSequence.new(v)
	end
	local ks = {}
	for i, x in v do
		table.insert(ks, NumberSequenceKeypoint.new((i - 1) / (#v - 1), x))
	end
	return NumberSequence.new(ks)
end
function Kit.colores(v: any): ColorSequence
	if typeof(v) == "ColorSequence" then
		return v
	elseif typeof(v) == "Color3" then
		return ColorSequence.new(v)
	end
	local ks = {}
	for i, x in v do
		table.insert(ks, ColorSequenceKeypoint.new((i - 1) / (#v - 1), x))
	end
	return ColorSequence.new(ks)
end

-- Emisor de partículas con nombres cortos. `rate` se ajusta a la calidad gráfica.
function Kit.emisor(padre: Instance, o: any): ParticleEmitter
	local e = Instance.new("ParticleEmitter")
	e.Texture = R.tex[o.tex or "brillo"] or o.tex
	e.Color = Kit.colores(o.color or Color3.new(1, 1, 1))
	e.Size = Kit.sec(o.tam or 1)
	e.Transparency = Kit.sec(o.transp or { 0, 1 })
	e.Lifetime = if type(o.vida) == "table" then NumberRange.new(o.vida[1], o.vida[2]) else NumberRange.new(o.vida or 1)
	e.Speed = if type(o.vel) == "table" then NumberRange.new(o.vel[1], o.vel[2]) else NumberRange.new(o.vel or 0)
	e.SpreadAngle = if o.abre then Vector2.new(o.abre, o.abre) else Vector2.zero
	e.Acceleration = o.acel or Vector3.zero
	e.LightEmission = o.luz or 0
	e.LightInfluence = if (o.luz or 0) > 0 then 0 else 1
	e.Brightness = o.brillo or 1
	e.Drag = o.arrastre or 0
	e.Rotation = if o.rot == 0 then NumberRange.new(0) else NumberRange.new(-180, 180)
	e.RotSpeed = if o.giro then NumberRange.new(-o.giro, o.giro) else NumberRange.new(0)
	e.LockedToPart = o.fijo == true
	e.ZOffset = o.z or 0
	if o.orient then
		e.Orientation = o.orient
	end
	if o.forma then
		e.Shape = o.forma
	end
	if o.dir then
		e.EmissionDirection = o.dir
	end
	e:SetAttribute("rate", o.rate or 0)
	e.Rate = (o.rate or 0) * Calidad.particulas
	e.Parent = padre
	return e
end
-- Suelta `n` partículas en un punto y se limpia solo.
function Kit.rafaga(pos: Vector3, o: any)
	local at = Instance.new("Attachment")
	at.Parent = Workspace.Terrain
	at.WorldPosition = pos
	local e = Kit.emisor(at, o)
	e:Emit(math.max(1, math.floor((o.n or 10) * Calidad.particulas + 0.5)))
	Debris:AddItem(at, (if type(o.vida) == "table" then o.vida[2] else o.vida or 1) + 0.3)
end

function Kit.cartel(p: BasePart, texto: string, o: any): TextLabel
	local b = Instance.new("BillboardGui")
	b.Size = UDim2.fromScale(o.ancho or 8, o.alto or 2.5)
	b.StudsOffsetWorldSpace = Vector3.new(0, o.y or 0, 0)
	b.MaxDistance = o.lejos or 220
	b.LightInfluence = 0
	b.AlwaysOnTop = o.encima == true
	local t = Instance.new("TextLabel")
	t.Size = UDim2.fromScale(1, 1)
	t.BackgroundTransparency = 1
	t.TextScaled = true
	t.FontFace = Font.fromEnum(o.fuente or Enum.Font.LuckiestGuy)
	t.TextColor3 = o.color or Color3.new(1, 1, 1)
	t.Text = texto
	local s = Instance.new("UIStroke")
	s.Color = o.borde or Color3.fromRGB(30, 18, 60)
	s.Thickness = o.grosor or 3
	s.Parent = t
	t.Parent = b
	b.Parent = p
	return t
end
-- Texto plano sobre la cara frontal de una pieza.
function Kit.rotulo(p: BasePart, texto: string, color: Color3, cara: Enum.NormalId?)
	local g = Instance.new("SurfaceGui")
	g.Face = cara or Enum.NormalId.Front
	g.SizingMode = Enum.SurfaceGuiSizingMode.PixelsPerStud
	g.PixelsPerStud = 40
	g.LightInfluence = 0
	local t = Instance.new("TextLabel")
	t.Size = UDim2.fromScale(0.94, 0.8)
	t.Position = UDim2.fromScale(0.03, 0.1)
	t.BackgroundTransparency = 1
	t.TextScaled = true
	t.FontFace = Font.fromEnum(Enum.Font.LuckiestGuy)
	t.TextColor3 = color
	t.Text = texto
	t.Parent = g
	g.Parent = p
end

-- Terreno por función de altura. o: centro, radio, y0, y1, agua, altura(x, z), material(x, z, h, y). Coordenadas relativas al centro.
local hechos = {}
function Kit.terreno(o: any)
	if hechos[o.centro] then
		return
	end
	hechos[o.centro] = true
	local T = Workspace.Terrain
	local r, bloque = math.ceil(o.radio / 4) * 4, 128
	local ny = (o.y1 - o.y0) / 4
	for bx = -r, r - 1, bloque do
		for bz = -r, r - 1, bloque do
			local ax, az = math.min(bloque, r - bx), math.min(bloque, r - bz)
			local nx, nz = ax / 4, az / 4
			local mat, sol, liq = table.create(nx), table.create(nx), table.create(nx)
			for i = 1, nx do
				local m, s, l = table.create(ny), table.create(ny), table.create(ny)
				for j = 1, ny do
					m[j], s[j], l[j] = table.create(nz, Enum.Material.Air), table.create(nz, 0), table.create(nz, 0)
				end
				local x = bx + i * 4 - 2
				for k = 1, nz do
					local z = bz + k * 4 - 2
					local h = o.altura(x, z)
					for j = 1, ny do
						local y = o.y0 + (j - 1) * 4
						local oc = math.clamp((h - y) / 4, 0, 1)
						if oc > 0 then
							s[j][k] = oc
							m[j][k] = o.material(x, z, h, y)
						end
						if o.agua and y < o.agua and oc < 1 then
							l[j][k] = 1
						end
					end
				end
				mat[i], sol[i], liq[i] = m, s, l
			end
			local a = Vector3.new(o.centro.X + bx, o.y0, o.centro.Z + bz)
			T:WriteVoxelChannels(Region3.new(a, a + Vector3.new(ax, ny * 4, az)), 4, { SolidMaterial = mat, SolidOccupancy = sol, LiquidOccupancy = liq })
			if o.pausa then
				task.wait()
			end
		end
	end
end
local mares = {}
function Kit.mar(centro: Vector3, lado: number, nivel: number, hueco: number)
	if mares[centro] then
		return
	end
	mares[centro] = true
	-- Cuatro bloques alrededor del cuadrado que ya tiene terreno.
	local T, g = Workspace.Terrain, (lado - hueco) / 2
	for _, d in { { 0, (hueco + g) / 2, lado, g }, { 0, -(hueco + g) / 2, lado, g }, { (hueco + g) / 2, 0, g, hueco }, { -(hueco + g) / 2, 0, g, hueco } } do
		T:FillBlock(CFrame.new(centro.X + d[1], nivel - 4, centro.Z + d[2]), Vector3.new(d[3], 8, d[4]), Enum.Material.Water)
	end
end
return Kit
