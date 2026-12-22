--!nonstrict
-- Cuenta final antes de ganar: 5, 4 y luego 3, 2, 1 más lentos. Mientras cuenta, el público aún puede impedirlo.
local Fx = require(script.Parent:WaitForChild("Fx"))
local Cine = require(script.Parent:WaitForChild("Cine"))

local Meta = {}
local PASOS = { { 5, 0.9 }, { 4, 0.9 }, { 3, 1.7 }, { 2, 2 }, { 1, 2.4 } }

-- `sigue` dice si el jugador continúa en la meta. Se llama a `ganar` solo si aguanta toda la cuenta.
function Meta.contar(mapa: any, sigue: () -> boolean, ganar: () -> ())
	if mapa.contando or mapa.ganando then
		return
	end
	mapa.contando = true
	local partida = Fx.partida
	task.spawn(function()
		local ok = true
		for _, p in PASOS do
			mapa.ctx.final(p[1], p[2])
			Fx.sonido("cuenta", nil, 0.8 + (5 - p[1]) * 0.12)
			if p[1] <= 3 then
				Fx.sonido("golpe", 1, 0.6)
				Cine.sacudir(0.35)
				Cine.fov(-6)
			end
			local t0 = os.clock()
			while ok and os.clock() - t0 < p[2] do
				task.wait(0.05)
				if not mapa.viva or partida ~= Fx.partida then
					mapa.contando = false
					mapa.ctx.final(nil)
					return
				end
				ok = sigue()
			end
			if not ok then
				break
			end
		end
		mapa.contando = false
		mapa.ctx.final(nil)
		if ok then
			ganar()
		else
			Fx.sonido("malo")
			mapa.ctx.aviso("¡Casi! Se canceló la victoria")
		end
	end)
end

return Meta