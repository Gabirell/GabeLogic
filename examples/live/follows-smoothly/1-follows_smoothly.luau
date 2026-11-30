-- Patch: Follows smoothly
-- Made with GabeLogic. Change the boxes or this text: each one changes the other.

function update(self, dt)
    -- Every frame [1]
    -- Glide after the player [8]
    local place_of_2: any = gabe.place("#2" --[[Player]])
    local x_of_vector_3: number = (place_of_2)["x"]
    local smooth_5: number = gabe.smooth(self, "5", x_of_vector_3, 0.8)
    local x_of_vector_4: number = (place_of_2)["z"]
    local smooth_6: number = gabe.smooth(self, "6", x_of_vector_4, 0.8)
    local vector_7: any = { x = smooth_5, y = 0.5, z = smooth_6 }
    gabe.set_prop(("#" .. self.id), "position", (vector_7).x, (vector_7).y, (vector_7).z)

    -- Key pressed [9]
    local down9 = gabe.key("Space")
    if down9 and not self._k9 then
        -- Add to number [10]
        gabe.add("jumps", 1)
        -- Show text on screen [11]
        gabe.show_text("Space pressed {jumps} times", 0, "top", self.id)
    end
    self._k9 = down9
end

--[[ GabeLogic layout: where each box sits on the canvas (the code above is the whole logic)
@1 every_frame 0 60
@2 place_of 0 230
@3 vector_parts 230 200
@4 vector_parts 230 380
@5 smooth 480 200
@6 smooth 480 380
@7 make_vector 730 260
@8 set_place 980 60 {"icon":"🐾"}
@9 key_pressed 0 560 {"icon":"⌨"}
@10 add_number 260 560
@11 show_text 520 560
]]