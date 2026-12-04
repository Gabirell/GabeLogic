-- Patch: Pulsing lamp
-- Made with GabeLogic. Change the boxes or this text: each one changes the other.

function update(self, dt)
    -- Every frame [1]
    -- Set size [7]
    local wave_2: number = (0.5 + math.sin(gabe.time() * math.pi * 2 * 0.4) * 0.5)
    local map_range_8: number = (0.8 + (wave_2 - 0) / (1 - 0) * (1.4 - 0.8))
    gabe.set_prop(("#" .. self.id), "size", map_range_8, map_range_8, map_range_8)
end

--[[ GabeLogic layout: where each box sits on the canvas (the code above is the whole logic)
@1 every_frame 0 60
@2 wave 0 220
@7 set_size 520 60
@8 map_range 260 220
]]