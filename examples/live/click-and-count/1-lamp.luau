-- Patch: Lamp
-- Made with GabeLogic. Change the boxes or this text: each one changes the other.

function update(self, dt)
    -- Clicked [1]
    local down1 = gabe.key("MouseLeft") and gabe.mouse_on("#" .. self.id)
    if down1 and not self._c1 then
        -- Count up [2]
        gabe.remember(self, "clicks", gabe.recall(self, "clicks", 0) + 1)
        -- Show text on screen [3]
        local remembered_5: any = gabe.recall(self, "clicks", 0)
        local item_of_list_4: any = gabe.item({ "Hello!", "Again?", "Stop it!", "Fine. Bigger it is." }, remembered_5)
        gabe.show_text(item_of_list_4, 2, "top", self.id)
    end
    self._c1 = gabe.key("MouseLeft")

    -- Every frame [6]
    -- Set size [7]
    local remembered_10: any = gabe.recall(self, "clicks", 0)
    local item_of_list_8: any = gabe.item({ 1, 1.2, 1.4, 1.7 }, remembered_10)
    local smooth_9: number = gabe.smooth(self, "9", item_of_list_8, 0.3)
    gabe.set_prop(("#" .. self.id), "size", smooth_9, smooth_9, smooth_9)
end

--[[ GabeLogic layout: where each box sits on the canvas (the code above is the whole logic)
@1 clicked 0 40 {"icon":"🖱","note":"click the Lamp on the stage"}
@2 count_up 260 40
@3 show_text 520 40
@4 list_item 260 240
@5 remembered 0 300
@6 every_frame 0 480
@7 set_size 520 480 {"icon":"📏","note":"each click a size further along the list, smoothly; past the end it starts again"}
@8 list_item 260 560
@9 smooth 400 675
@10 remembered 0 620
]]