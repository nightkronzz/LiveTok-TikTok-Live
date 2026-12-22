--!strict
-- Recoge los eventos del puente de LiveTok con el código del jugador.
-- La clave es la pública de Supabase: solo permite llamar a rbx_pull, que es de solo lectura.
local HttpService = game:GetService("HttpService")

local BASE = "https://njywardkqjymedespvqu.supabase.co"
local CLAVE = "sb_publishable_IgXlguBswOEWjDCIUa4UEA_5eTEZrjO"

local Puente = {}

export type Respuesta = { ok: boolean, cur: number?, ev: { any }? }

-- Solo en Studio: el atributo «PuentePrueba» de ServerScriptService apunta a un puente local para probar sin cuenta.
local function base(): string
	if game:GetService("RunService"):IsStudio() then
		local prueba = game:GetService("ServerScriptService"):GetAttribute("PuentePrueba")
		if type(prueba) == "string" and prueba ~= "" then
			return prueba
		end
	end
	return BASE
end

-- «T-ABCD2345» → "T", "ABCD2345". Sin letra delante devuelve "", código. Si no es válido, nil.
function Puente.limpiarCodigo(texto: any): (string?, string?)
	if type(texto) ~= "string" then
		return nil, nil
	end
	local c = string.upper((string.gsub(texto, "[%s%-]", "")))
	if not string.match(c, "^[A-Z2-9]+$") then
		return nil, nil
	end
	if #c == 9 then
		return string.sub(c, 1, 1), string.sub(c, 2)
	elseif #c == 8 then
		return "", c
	end
	return nil, nil
end

-- Devuelve (respuesta, nil) o (nil, motivo).
function Puente.pedir(codigo: string, desde: number?, estado: any): (Respuesta?, string?)
	local cuerpo: any = { p_code = codigo, p_state = estado }
	if desde then
		cuerpo.p_after = desde
	end
	local ok, r = pcall(function()
		return HttpService:RequestAsync({
			Url = base() .. "/rest/v1/rpc/rbx_pull",
			Method = "POST",
			Headers = { ["Content-Type"] = "application/json", ["apikey"] = CLAVE },
			Body = HttpService:JSONEncode(cuerpo),
		})
	end)
	if not ok then
		return nil, tostring(r)
	end
	if not r.Success then
		return nil, "HTTP " .. tostring(r.StatusCode)
	end
	local bien, datos = pcall(HttpService.JSONDecode, HttpService, r.Body)
	if not bien or type(datos) ~= "table" then
		return nil, "respuesta no válida"
	end
	return datos, nil
end

return Puente
