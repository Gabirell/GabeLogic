-- Patch: Breathing lamp
-- Made with GabeLogic. Change the boxes or this text: each one changes the other.

function update(self, dt)
    -- Every frame [1]
    -- Set colour [6]
    local colour_3: any = { r = 0.2, g = 0.4, b = 1 }
    local colour_4: any = { r = 1, g = 0.6, b = 0.1 }
    local wave_2: number = (0.5 + math.sin(gabe.time() * math.pi * 2 * 0.4) * 0.5)
    local mix_colours_5: any = gabe.mix(colour_3, colour_4, wave_2)
    gabe.set_prop(("#" .. self.id), "colour", (mix_colours_5).r, (mix_colours_5).g, (mix_colours_5).b)
    -- Set size [7]
    local wave_2: number = (0.5 + math.sin(gabe.time() * math.pi * 2 * 0.4) * 0.5)
    local map_range_8: number = (0.8 + (wave_2 - 0) / (1 - 0) * (1.4 - 0.8))
    gabe.set_prop(("#" .. self.id), "size", map_range_8, map_range_8, map_range_8)
end

--[[ GabeLogic layout: where each box sits on the canvas (the code above is the whole logic)
@1 every_frame 0 60
@2 wave 0 200 {"icon":"🌊","note":"0 to 1 and back, every 2.5 s","title":"Breath"}
@3 make_colour 0 420
@4 make_colour 0 580
@5 mix_colours 280 470
@6 set_colour 520 60 {"icon":"💡"}
@7 set_size 780 60
@8 map_range 520 260
@9 frame -24 368 {"colour":[90,190,120],"h":"340","title":"Two colours, mixed by the breath","w":"528"}
@10 frame 496 8 {"colour":[230,140,70],"h":"226","title":"What it changes on the lamp","w":"508"}
]]