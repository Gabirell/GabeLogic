-- Patch: Door
-- Made with GabeLogic. Change the boxes or this text: each one changes the other.

function update(self, dt)
    -- Every frame [1]
    -- Slide up when open [6]
    local number_2: number = gabe.get("open")
    local map_range_3: number = (1 + (number_2 - 0) / (1 - 0) * (3 - 1))
    local smooth_4: number = gabe.smooth(self, "4", map_range_3, 0.5)
    local vector_5: any = { x = 0, y = smooth_4, z = 4 }
    gabe.set_prop(("#" .. self.id), "position", (vector_5).x, (vector_5).y, (vector_5).z)
end

--[[ GabeLogic layout: where each box sits on the canvas (the code above is the whole logic)
@1 every_frame 0 60
@2 number 0 230
@3 map_range 240 230
@4 smooth 480 230
@5 make_vector 720 230
@6 set_place 960 60 {"icon":"🚪","note":"reads the shared number 'open' the switch sets"}
]]