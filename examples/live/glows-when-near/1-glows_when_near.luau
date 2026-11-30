-- Patch: Glows when near
-- Made with GabeLogic. Change the boxes or this text: each one changes the other.

function update(self, dt)
    -- Every frame [1]
    -- Set colour [8]
    local colour_5: any = { r = 0.15, g = 0.15, b = 0.2 }
    local colour_6: any = { r = 1, g = 0.9, b = 0.3 }
    local distance_to_2: number = gabe.distance(self, "#2" --[[Player]])
    local map_range_3: number = (1 + (distance_to_2 - 0) / (6 - 0) * (0 - 1))
    local keep_between_4: number = math.clamp(map_range_3, 0, 1)
    local mix_colours_7: any = gabe.mix(colour_5, colour_6, keep_between_4)
    gabe.set_prop(("#" .. self.id), "colour", (mix_colours_7).r, (mix_colours_7).g, (mix_colours_7).b)
    -- Show value [9]
    local distance_to_2: number = gabe.distance(self, "#2" --[[Player]])
    local round_10: number = math.round(distance_to_2)
    gabe.hide_text("v" .. self.id .. ":9")
    gabe.show_text("metres to the lamp" .. ": " .. tostring(round_10), 0, "top", "v" .. self.id .. ":9")
end

--[[ GabeLogic layout: where each box sits on the canvas (the code above is the whole logic)
@1 every_frame 0 60
@2 distance 0 230
@3 map_range 250 230 {"note":"0 m → 1, 6 m → 0","title":"Near means bright"}
@4 clamp 500 230
@5 make_colour 250 450
@6 make_colour 250 590
@7 mix_colours 750 330
@8 set_colour 1000 60
@9 show_value 1250 60
@10 round 1250 260
]]